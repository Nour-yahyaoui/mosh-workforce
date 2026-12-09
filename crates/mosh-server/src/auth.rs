//! GitHub-only OAuth with short-lived, browser-bound flows and one-use desk handoffs.
//! Only hashes of application bearer tokens are persisted; GitHub tokens are discarded.
use std::{collections::HashMap, sync::Arc, time::{Duration, Instant}};
use actix_web::{cookie::{Cookie, SameSite}, get, post, web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::AppState;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::sync::Mutex;
use uuid::Uuid;

pub fn disabled() -> bool { std::env::var("MOSH_AUTH_DISABLED").as_deref()==Ok("1") }
pub fn random() -> String { format!("{}{}",Uuid::new_v4().simple(),Uuid::new_v4().simple()) }
pub fn hash(value:&str)->String { format!("{:x}",Sha256::digest(value.as_bytes())) }
#[derive(Clone,Serialize,Deserialize)]
pub struct Account { pub id:String, pub login:String }
struct Flow { expires:Instant, browser:String, desk:Option<(String,String,String)> }
struct Handoff { expires:Instant, challenge:String, account:Account }
pub struct Auth {
    pub pool:Option<PgPool>,
    flows:Mutex<HashMap<String,Flow>>,
    handoffs:Mutex<HashMap<String,Handoff>>,
    accounts:Mutex<HashMap<String,web::Data<crate::AppState>>>,
    client:reqwest::Client,
    github:String,
}
impl Auth {
    pub async fn new(pool:Option<PgPool>)->std::io::Result<Self> {
        if !disabled() {
            let pool=pool.as_ref().ok_or_else(||std::io::Error::other("Account authentication requires a working DATABASE_URL"))?;
            for query in [
                "CREATE TABLE IF NOT EXISTS mosh_accounts (id TEXT PRIMARY KEY, github_id BIGINT UNIQUE NOT NULL, login TEXT NOT NULL)",
                "CREATE TABLE IF NOT EXISTS mosh_auth_sessions (token_hash TEXT PRIMARY KEY, account_id TEXT NOT NULL REFERENCES mosh_accounts(id), expires_at TIMESTAMPTZ NOT NULL)",
                "CREATE INDEX IF NOT EXISTS mosh_auth_expiry ON mosh_auth_sessions(expires_at)",
            ] { sqlx::query(query).execute(pool).await.map_err(std::io::Error::other)?; }
            for key in ["GITHUB_CLIENT_ID","GITHUB_CLIENT_SECRET","GITHUB_REDIRECT_URI"] {
                if std::env::var(key).unwrap_or_default().is_empty() { return Err(std::io::Error::other(format!("{key} is required for GitHub sign-in"))); }
            }
            validate_url(&std::env::var("GITHUB_REDIRECT_URI").unwrap_or_default()).map_err(std::io::Error::other)?;
        }
        let client=reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20)).build().map_err(std::io::Error::other)?;
        let github=std::env::var("MOSH_AUTH_TEST_GITHUB_URL").unwrap_or_else(|_|"https://github.com".into());
        if github!="https://github.com" {
            let url=validate_url(&github).map_err(std::io::Error::other)?;
            if std::env::var("MOSH_AUTH_TEST_PROVIDER").as_deref()!=Ok("1") || !matches!(url.host_str(),Some("127.0.0.1"|"localhost")){return Err(std::io::Error::other("Test GitHub provider is restricted to explicitly enabled loopback tests"));}
        }
        Ok(Self{pool,github,flows:Mutex::new(HashMap::new()),handoffs:Mutex::new(HashMap::new()),accounts:Mutex::new(HashMap::new()),client})
    }
    pub async fn identify(&self, req:&HttpRequest)->Option<Account> {
        let token=bearer_token(req)?;
        if token.len()!=64 { return None; }
        sqlx::query_as::<_,(String,String)>("SELECT a.id,a.login FROM mosh_auth_sessions s JOIN mosh_accounts a ON a.id=s.account_id WHERE s.token_hash=$1 AND s.expires_at>now()")
            .bind(hash(&token)).fetch_optional(self.pool.as_ref()?).await.ok().flatten().map(|(id,login)|Account{id,login})
    }
    async fn issue(&self, account:&Account)->Result<String,String> {
        let token=random();
        let pool=self.pool.as_ref().ok_or("Account store unavailable")?;
        sqlx::query("DELETE FROM mosh_auth_sessions WHERE expires_at<=now()").execute(pool).await.map_err(|_|"Account store unavailable")?;
        sqlx::query("INSERT INTO mosh_auth_sessions(token_hash,account_id,expires_at) VALUES($1,$2,now()+interval '7 days')").bind(hash(&token)).bind(&account.id).execute(pool).await.map_err(|_|"Could not create account session")?;
        Ok(token)
    }
}
pub fn bearer_token(req:&HttpRequest)->Option<String>{
    req.headers().get("Authorization").and_then(|v|v.to_str().ok()).and_then(|s|s.strip_prefix("Bearer ")).map(str::to_owned)
        .or_else(||req.cookie("mosh_account").map(|c|c.value().to_owned()))
}
fn validate_url(raw:&str)->Result<reqwest::Url,String> {
    let url=reqwest::Url::parse(raw).map_err(|_|"Invalid configured authentication URL")?;
    let local=matches!(url.host_str(),Some("localhost"|"127.0.0.1"));
    if (url.scheme()!="https" && !(local&&url.scheme()=="http")) || !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() || url.query().is_some() {return Err("Authentication URLs require HTTPS (HTTP only on loopback), no credentials/query/fragment".into());}
    Ok(url)
}
/// Is this desk callback one the operator listed? `Ok(())` means yes; `Err` is what to tell the
/// caller, in words that name the fix.
///
/// The list is an exact, comma-separated allowlist. Nothing is inferred from a prefix, a Host
/// header or a pattern, because this value is where the browser is sent with a login code in it.
///
/// Two failures are distinguishable and used to look identical: the variable was never set, which
/// refuses *every* desk login and is a deployment mistake, and the value is set but does not
/// contain this callback, which is a mismatch worth printing both sides of.
pub fn desk_callback(return_to:&str,var:impl Fn(&str)->Option<String>)->Result<(),String> {
    if let Err(problem)=validate_url(return_to) {
        return Err(format!("The desk's callback address is not acceptable: {problem}"));
    }
    let Some(configured)=var("MOSH_DESK_CALLBACK_URLS") else {
        log::error!("desk sign-in refused: MOSH_DESK_CALLBACK_URLS is not set, so no desk callback is allowed");
        return Err("Desk sign-in is not configured on this server: MOSH_DESK_CALLBACK_URLS is unset, so no desk callback is allowed. Set it to this address and redeploy.".to_string());
    };
    if configured.split(',').any(|entry| entry.trim()==return_to) {
        return Ok(());
    }
    // Not a secret: it is the address the browser is already on. Printing both sides turns a
    // silent refusal into an obvious one -- usually a loopback spelling, or a port.
    log::warn!("desk sign-in refused: {return_to:?} is not in MOSH_DESK_CALLBACK_URLS ({configured:?})");
    Err(format!("Desk callback is not allowlisted by the server. It allows {configured:?}, not {return_to:?}."))
}

fn cookie(name:&str,value:String,seconds:i64)->Cookie<'static> {
    let secure=std::env::var("GITHUB_REDIRECT_URI").unwrap_or_default().starts_with("https://");
    Cookie::build(name.to_owned(),value).path("/").http_only(true).same_site(SameSite::Lax).secure(secure).max_age(actix_web::cookie::time::Duration::seconds(seconds)).finish()
}
fn error(message:&str)->HttpResponse {HttpResponse::BadRequest().insert_header(("Cache-Control","no-store")).json(json!({"error":message}))}
/// May a browser perform this write?
///
/// The bearer case is a caller, not a browser, and is decided by the token.
///
/// The browser case used to compare the `Origin` host against the request's own `Host` header.
/// That comparison contains its own answer: an attacker who points `rebind.evil` at this server
/// gets the victim's browser to send *both* headers naming `rebind.evil`, so they agree and the
/// write is allowed. It proved only that the attacker's page was on the attacker's host.
///
/// Now the `Origin`'s host has to be a name **this server answers to** — the same allow-list the
/// middleware enforces on `Host`, so the two can never be played against each other. A loopback
/// bind accepts its own names as before (see [`mosh_security::Hosts`]), because a port reachable
/// only from the operator's machine is not reachable by an attacker's DNS.
pub fn browser_write_allowed(req:&HttpRequest, hosts:&mosh_security::Hosts)->bool {
    if req.headers().get("Authorization").and_then(|v|v.to_str().ok()).is_some_and(|s|s.starts_with("Bearer ")) {return true;}
    if let Some(origin)=req.headers().get("Origin") {
        return origin.to_str().ok()
            .and_then(mosh_security::Hosts::origin_host)
            .is_some_and(|host| hosts.permits_origin(Some(&host)));
    }
    // No Origin header at all: a same-origin navigation the browser labelled as such.
    req.headers().get("Sec-Fetch-Site").and_then(|v|v.to_str().ok())==Some("same-origin")
}
/// The host allow-list this process was started with.
///
/// Fails closed: a write with no boundary in app data is refused rather than judged against a
/// list that does not exist. A missing boundary is a wiring bug, and the honest answer to a
/// wiring bug is "no".
fn hosts_of(req:&HttpRequest)->Option<mosh_security::Hosts> {
    req.app_data::<web::Data<crate::boundary::Boundary>>().map(|boundary|boundary.hosts.clone())
}

#[derive(Deserialize)]
struct Start {return_to:Option<String>,challenge:Option<String>,desk_state:Option<String>}
#[get("/auth/github")]
async fn start(auth:web::Data<Auth>,q:web::Query<Start>)->HttpResponse {
    if disabled(){return error("Sign-in is disabled only for development");}
    let desk=if let Some(return_to)=&q.return_to {
        // Every refusal below says *which* check failed, and logs it. A 400 with a status code
        // and nothing else is how this took three conversations: the operator could see that the
        // login failed and not one word about why.
        if let Err(reason)=desk_callback(return_to,|name|std::env::var(name).ok()){return error(&reason);}
        let challenge=q.challenge.clone().unwrap_or_default();let state=q.desk_state.clone().unwrap_or_default();
        if challenge.len()!=64 || !challenge.bytes().all(|b|b.is_ascii_hexdigit()) || state.len()!=64 || !state.bytes().all(|b|b.is_ascii_hexdigit()) {
            log::warn!("desk sign-in refused: challenge or desk_state is not 64 hex characters");
            return error("Invalid desk handoff binding");
        }
        Some((return_to.clone(),challenge,state))
    }else{None};
    let state=random();let browser=random();
    let mut flows=auth.flows.lock().await;flows.retain(|_,f|f.expires>Instant::now());
    if flows.len()>=2048{return error("Too many pending sign-ins; try again shortly");}
    flows.insert(state.clone(),Flow{expires:Instant::now()+Duration::from_secs(600),browser:hash(&browser),desk});drop(flows);
    let Ok(mut url)=reqwest::Url::parse(&format!("{}/login/oauth/authorize",auth.github)) else{
        log::error!("GITHUB url is not a valid base URL; cannot start sign-in");
        return error("Sign-in is misconfigured on this server. Contact the operator.");
    };
    url.query_pairs_mut().append_pair("client_id",&std::env::var("GITHUB_CLIENT_ID").unwrap_or_default()).append_pair("redirect_uri",&std::env::var("GITHUB_REDIRECT_URI").unwrap_or_default()).append_pair("state",&state);
    HttpResponse::Found().cookie(cookie("mosh_oauth",browser,600)).insert_header(("Location",url.to_string())).insert_header(("Cache-Control","no-store")).insert_header(("Referrer-Policy","no-referrer")).finish()
}
#[derive(Deserialize)]
struct Callback {code:Option<String>,state:Option<String>}
#[derive(Deserialize)]
struct GithubUser {id:i64,login:String}
#[get("/auth/github/callback")]
async fn callback(req:HttpRequest,auth:web::Data<Auth>,q:web::Query<Callback>)->HttpResponse {
    let state=q.state.as_deref().unwrap_or("");
    let Some(flow)=auth.flows.lock().await.remove(state) else{return error("Sign-in expired or already used. Continue with GitHub again.");};
    if flow.expires<=Instant::now() || req.cookie("mosh_oauth").map(|c|hash(c.value()))!=Some(flow.browser) {return error("Sign-in browser/state mismatch");}
    let Some(code)=q.code.as_ref().filter(|v|!v.is_empty()&&v.len()<1024) else{return error("GitHub authorization was cancelled. Continue with GitHub to retry.");};
    let result=async {
        let response=auth.client.post(format!("{}/login/oauth/access_token",auth.github)).header("Accept","application/json").form(&[("client_id",std::env::var("GITHUB_CLIENT_ID").unwrap_or_default()),("client_secret",std::env::var("GITHUB_CLIENT_SECRET").unwrap_or_default()),("code",code.clone()),("redirect_uri",std::env::var("GITHUB_REDIRECT_URI").unwrap_or_default())]).send().await.map_err(|_|"GitHub authorization unavailable")?;
        let value:serde_json::Value=response.error_for_status().map_err(|_|"GitHub rejected authorization")?.json().await.map_err(|_|"Invalid GitHub authorization response")?;
        let token=value["access_token"].as_str().ok_or("GitHub rejected authorization")?;
        let user:GithubUser=auth.client.get(if auth.github=="https://github.com"{"https://api.github.com/user".to_owned()}else{format!("{}/user",auth.github)}).header("User-Agent","mosh-workforce").bearer_auth(token).send().await.map_err(|_|"GitHub identity unavailable")?.error_for_status().map_err(|_|"GitHub identity rejected")?.json().await.map_err(|_|"Invalid GitHub identity")?;
        if user.id<=0 || user.login.len()>100{return Err("Invalid GitHub account");}
        let (id,login)=sqlx::query_as::<_,(String,String)>("INSERT INTO mosh_accounts(id,github_id,login) VALUES($1,$2,$3) ON CONFLICT(github_id) DO UPDATE SET login=EXCLUDED.login RETURNING id,login").bind(Uuid::new_v4().to_string()).bind(user.id).bind(user.login).fetch_one(auth.pool.as_ref().ok_or("Account store unavailable")?).await.map_err(|_|"Could not save account")?;
        Ok(Account{id,login})
    }.await;
    let account=match result{Ok(a)=>a,Err(e)=>return error(e)};
    if let Some((return_to,challenge,state))=flow.desk {
        let code=random();let mut handoffs=auth.handoffs.lock().await;handoffs.retain(|_,h|h.expires>Instant::now());
        if handoffs.len()>=2048{return error("Too many pending logins");}
        handoffs.insert(hash(&code),Handoff{expires:Instant::now()+Duration::from_secs(60),challenge,account});
        let Ok(mut url)=reqwest::Url::parse(&return_to) else{
            log::error!("desk return_to was validated but does not parse as a URL");
            return error("The desk callback is misconfigured. Contact the operator.");
        };url.query_pairs_mut().append_pair("code",&code).append_pair("state",&state);
        HttpResponse::Found().cookie(cookie("mosh_oauth",String::new(),0)).insert_header(("Location",url.to_string())).insert_header(("Cache-Control","no-store")).insert_header(("Referrer-Policy","no-referrer")).finish()
    }else{
        match auth.issue(&account).await {Ok(token)=>HttpResponse::Found().cookie(cookie("mosh_account",token,604800)).cookie(cookie("mosh_oauth",String::new(),0)).insert_header(("Location","/")).insert_header(("Cache-Control","no-store")).finish(),Err(e)=>error(&e)}
    }
}
#[derive(Deserialize)]
struct Exchange {code:String,verifier:String}
#[post("/auth/exchange")]
async fn exchange(auth:web::Data<Auth>,body:web::Json<Exchange>)->HttpResponse {
    let Some(h)=auth.handoffs.lock().await.remove(&hash(&body.code)) else{return error("Login handoff expired or already used");};
    // The verifier is the secret half of the PKCE pair: whoever can guess it inherits the
    // account. Compared in constant time, and the length is checked first because a
    // constant-time comparison of unequal slices is a panic.
    let verifier_matches = body.verifier.len()==64
        && mosh_security::secret::equals(&hash(&body.verifier), &h.challenge);
    if h.expires<=Instant::now() || !verifier_matches{return error("Login binding mismatch");}
    match auth.issue(&h.account).await{Ok(token)=>HttpResponse::Ok().insert_header(("Cache-Control","no-store")).json(json!({"token":token,"account":h.account})),Err(e)=>error(&e)}
}
#[get("/auth/me")]
async fn me(req:HttpRequest,auth:web::Data<Auth>)->HttpResponse {
    match auth.identify(&req).await{Some(account)=>HttpResponse::Ok().insert_header(("Cache-Control","no-store")).json(json!({"account":account})),None=>HttpResponse::Unauthorized().json(json!({"error":"Continue with GitHub"}))}
}
#[post("/auth/logout")]
async fn logout(req:HttpRequest,auth:web::Data<Auth>)->HttpResponse {
    let Some(hosts)=hosts_of(&req) else{return HttpResponse::InternalServerError().json(json!({"error":"security boundary not configured"}))};
    if !browser_write_allowed(&req,&hosts){return HttpResponse::Forbidden().finish();}
    if let Some(account)=auth.identify(&req).await{
        // Never hold the shared account-cache lock while closing database pools.
        let workspace=auth.accounts.lock().await.get(&account.id).map(|state|state.workspace.clone());
        if let Some(workspace)=workspace {workspace.neon.revoke_all().await;}
    }
    let token=req.headers().get("Authorization").and_then(|v|v.to_str().ok()).and_then(|s|s.strip_prefix("Bearer ")).map(str::to_owned).or_else(||req.cookie("mosh_account").map(|c|c.value().to_owned())).unwrap_or_default();
    if let Some(pool)=&auth.pool {if sqlx::query("DELETE FROM mosh_auth_sessions WHERE token_hash=$1").bind(hash(&token)).execute(pool).await.is_err(){return HttpResponse::ServiceUnavailable().finish();}}
    HttpResponse::Ok().cookie(cookie("mosh_account",String::new(),0)).insert_header(("Cache-Control","no-store")).json(json!({"signed_out":true}))
}
pub fn routes(c:&mut web::ServiceConfig){c.service(start).service(callback).service(exchange).service(me).service(logout);}

pub async fn scoped(auth:&Auth,base:&crate::AppState,account:&Account)->std::io::Result<web::Data<crate::AppState>> {
    let mut accounts=auth.accounts.lock().await;
    if let Some(state)=accounts.get(&account.id){return Ok(state.clone());}
    let files_dir=base.files_dir.join("accounts").join(&account.id);tokio::fs::create_dir_all(&files_dir).await?;
    let workspace=mosh_desk::new_workspace(base.workspace_root.join("accounts").join(&account.id),base.workspace_registry.clone(),&base.workspace_brain,base.workspace_port).await?;
    let state=web::Data::new(crate::AppState{providers:base.providers.clone(),boundary:base.boundary.clone(),meter:base.meter.clone(),workspace,workspace_root:base.workspace_root.clone(),workspace_registry:base.workspace_registry.clone(),workspace_brain:base.workspace_brain.clone(),workspace_port:base.workspace_port,pool:Arc::clone(&base.pool),model:base.model.clone(),groq_url:base.groq_url.clone(),db:base.db.scoped(&account.id),files_dir,agent:crate::agent::SupportAgent::new(None),research:crate::agent::ResearchAgent::new()});
    accounts.insert(account.id.clone(),state.clone());Ok(state)
}


/// The request gate: refuse cookie-authenticated writes that did not come from our own
/// pages, resolve the caller's account-scoped workspace, and install the headers every
/// authenticated reply carries. It runs in front of every route, so it lives beside the OAuth
/// code it consults rather than in `main.rs`, whose ratchet it would otherwise defeat.
pub async fn gate(mut req:actix_web::dev::ServiceRequest,next:actix_web::middleware::Next<impl actix_web::body::MessageBody + 'static>)->Result<actix_web::dev::ServiceResponse<actix_web::body::BoxBody>,actix_web::Error>{
    let public=matches!(req.path(),"/"|"/api/health"|"/health") || req.path().starts_with("/auth/");
    if !crate::auth::disabled() && req.path()=="/" {
        let Some(auth)=req.app_data::<web::Data<crate::auth::Auth>>() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        if auth.identify(req.request()).await.is_none(){return Ok(req.into_response(HttpResponse::Ok().insert_header(("Cache-Control","no-store")).content_type("text/html; charset=utf-8").body(include_str!("../../../shared/login.html").replace("__LOGIN_URL__","/auth/github"))));}
    }
    if !crate::auth::disabled() && (!public || req.path()=="/") {
        let Some(auth)=req.app_data::<web::Data<crate::auth::Auth>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        let Some(account)=auth.identify(req.request()).await else{return Ok(req.into_response(HttpResponse::Unauthorized().insert_header(("Cache-Control","no-store")).json(json!({"error":"Continue with GitHub","login_url":"/auth/github"}))));};
        if !matches!(*req.method(),actix_web::http::Method::GET|actix_web::http::Method::HEAD|actix_web::http::Method::OPTIONS) {
            let Some(hosts)=crate::auth::hosts_of(req.request()) else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"security boundary not configured"}))))};
            if !crate::auth::browser_write_allowed(req.request(),&hosts){return Ok(req.into_response(HttpResponse::Forbidden().finish()));}
        }
        if req.path().starts_with("/webhook/") || req.path().starts_with("/api/wall/") || req.path().starts_with("/api/desk/wall/") || req.path()=="/start-wall" {return Ok(req.into_response(HttpResponse::Forbidden().json(json!({"error":"Legacy shared integrations are disabled in account mode"}))));}
        let Some(base)=req.app_data::<web::Data<AppState>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        let scoped=crate::auth::scoped(&auth,&base,&account).await.map_err(actix_web::error::ErrorInternalServerError)?;
        let token=crate::auth::bearer_token(req.request()).unwrap_or_default();
        scoped.workspace.storage.set_identity(&account.login,&format!("Bearer {token}")).await;
        let mut data=actix_web::dev::Extensions::new();data.insert(scoped.workspace.clone());data.insert(scoped);req.add_data_container(std::rc::Rc::new(data));
    }
    let mut response=next.call(req).await?.map_into_boxed_body();
    if !crate::auth::disabled(){
        response.headers_mut().insert(actix_web::http::header::CACHE_CONTROL,actix_web::http::header::HeaderValue::from_static("no-store"));
        response.headers_mut().insert(actix_web::http::header::REFERRER_POLICY,actix_web::http::header::HeaderValue::from_static("no-referrer"));
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authentication_urls_reject_credential_and_redirect_tricks(){
        for raw in ["http://public.example/callback","https://u:p@brain.example/callback","https://brain.example/callback?next=evil","https://brain.example/callback#evil","file:///secret"]{assert!(validate_url(raw).is_err(),"{raw}");}
        for raw in ["https://brain.example/auth/github/callback","http://localhost:3000/auth/callback","http://127.0.0.1:8080"]{assert!(validate_url(raw).is_ok(),"{raw}");}
        assert_ne!(random(),random());assert_eq!(hash("hello").len(),64);
    }
    #[test]
    fn the_login_handoff_binding_compares_the_verifier_in_constant_time(){
        // The shape the route uses. `hash()` is SHA-256, so a near-miss verifier is as good as
        // a random guess -- but the comparison that decides it must not leak how close it was.
        let challenge=hash("the-real-verifier");
        assert!(mosh_security::secret::equals(&hash("the-real-verifier"),&challenge));
        assert!(!mosh_security::secret::equals(&hash("the-real-verifieR"),&challenge));
        assert!(!mosh_security::secret::equals(&hash(""),&challenge));
        // A wrong-length verifier is refused before any comparison happens; a 64-character
        // requirement is what keeps that check from being the leak instead.
        assert!(!mosh_security::secret::equals(&hash("short"),&challenge));
    }
    /// A stand-in for the environment, so the decision is testable without one.
    ///
    /// The slice is `'a` rather than the closure capture's own lifetime: `impl Trait + 'a` ties
    /// the returned closure to the *borrow*, not to the temporary it was built from. Getting that
    /// wrong is a "missing lifetime specifier" at the signature, which is the compiler being
    /// kinder than it has to be.
    fn env<'a>(pairs:&'a [(&'a str,&'a str)])->impl Fn(&str)->Option<String>+'a {
        move |name|pairs.iter().find(|(k,_)|*k==name).map(|(_,v)|v.to_string())
    }

    #[test]
    fn an_allowlisted_desk_callback_is_accepted(){
        let ok=desk_callback("http://localhost:3000/auth/callback",env(&[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")]));
        assert!(ok.is_ok(),"{ok:?}");
    }

    #[test]
    fn both_loopback_spellings_are_accepted_when_both_are_listed(){
        let vars=[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback,http://127.0.0.1:3000/auth/callback")];
        assert!(desk_callback("http://localhost:3000/auth/callback",env(&vars)).is_ok());
        assert!(desk_callback("http://127.0.0.1:3000/auth/callback",env(&vars)).is_ok());
        // Whitespace around an entry is not part of it.
        let padded=[("MOSH_DESK_CALLBACK_URLS"," http://localhost:3000/auth/callback , http://127.0.0.1:3000/auth/callback ")];
        assert!(desk_callback("http://127.0.0.1:3000/auth/callback",env(&padded)).is_ok());
    }

    #[test]
    fn an_unset_variable_says_so_rather_than_blaming_the_address(){
        // This is the failure that refuses every desk login at once, and it used to be
        // indistinguishable from a mismatch. The message has to name the variable.
        let refused=desk_callback("http://localhost:3000/auth/callback",env(&[])).expect_err("unset");
        assert!(refused.contains("MOSH_DESK_CALLBACK_URLS"),"{refused}");
        assert!(refused.contains("not configured"),"{refused}");
    }

    #[test]
    fn a_mismatch_prints_both_sides(){
        // The usual cause is a spelling or a port, so showing what is configured and what was
        // asked for is the whole diagnosis.
        let refused=desk_callback("http://localhost:3001/auth/callback",env(&[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")])).expect_err("mismatch");
        assert!(refused.contains("3001"),"{refused}");
        assert!(refused.contains("3000"),"{refused}");
    }

    #[test]
    fn the_allowlist_is_exact_and_cannot_be_widened_by_a_prefix(){
        // A prefix match here would let an attacker have a login code delivered to their origin.
        let vars=[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")];
        for wrong in ["http://localhost:3000/auth/callback/evil","http://localhost:3000/auth/callback?x=1","http://evil.example/auth/callback","https://localhost:3000/auth/callback"]{
            assert!(desk_callback(wrong,env(&vars)).is_err(),"{wrong} was accepted");
        }
    }

    #[test]
    fn an_address_that_is_not_https_or_loopback_http_is_refused_before_the_list(){
        // A public plaintext callback would carry the login code in the clear, so it never
        // reaches the allowlist check.
        for wrong in ["http://desk.example/auth/callback","file:///etc/passwd","http://u:p@localhost:3000/auth/callback"]{
            let refused=desk_callback(wrong,env(&[("MOSH_DESK_CALLBACK_URLS",wrong)])).expect_err(wrong);
            assert!(refused.contains("not acceptable"),"{wrong}: {refused}");
        }
    }
}
