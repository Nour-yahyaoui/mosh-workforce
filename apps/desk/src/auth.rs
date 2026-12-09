//! Browser-for-frontend authentication. Brain bearer tokens never enter browser JSON,
//! cookies, URLs, localStorage or persisted desk configuration.
use std::{collections::HashMap,time::{Duration,Instant}};
use actix_web::{cookie::{Cookie,SameSite},get,post,web,HttpRequest,HttpResponse};
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use tokio::sync::Mutex;
use uuid::Uuid;
use crate::{storage::DeskStorage,storage,AppState};
fn random()->String{format!("{}{}",Uuid::new_v4().simple(),Uuid::new_v4().simple())}
fn hash(v:&str)->String{format!("{:x}",Sha256::digest(v.as_bytes()))}
pub fn disabled()->bool{std::env::var("MOSH_AUTH_DISABLED").as_deref()==Ok("1")}
#[derive(Clone,Serialize,Deserialize)]
pub struct Account{pub id:String,pub login:String}
struct Login{expires:Instant,verifier:String,state:String}
#[derive(Clone)]
struct Session{expires:Instant,token:String,account:Account}
pub struct Auth{
    logins:Mutex<HashMap<String,Login>>,
    sessions:Mutex<HashMap<String,Session>>,
    accounts:Mutex<HashMap<String,web::Data<AppState>>>,
    brain:String,
    origin:String,
    client:reqwest::Client,
}
impl Auth{
    /// `origin` is the address this desk answers on, worked out once by the caller from the bind
    /// it actually listened on. It is not re-derived here from a default: a desk started on
    /// another port, or on a wildcard bind, would otherwise compare the browser's real origin
    /// against localhost:3000 and refuse the account's own writes.
    pub fn new(origin:String)->std::io::Result<Self>{
        let brain=std::env::var("MOSH_BRAIN_URL").unwrap_or_else(|_|"https://mosh-workforce.onrender.com".into()).trim_end_matches('/').to_owned();
        let origin=origin.trim_end_matches('/').to_owned();
        if !disabled(){for raw in [&brain,&origin]{let url=reqwest::Url::parse(raw).map_err(std::io::Error::other)?;if (url.scheme()!="https" && !(url.scheme()=="http"&&matches!(url.host_str(),Some("localhost"|"127.0.0.1")))) || !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some(){return Err(std::io::Error::other("Auth URLs require HTTPS, or HTTP loopback only, and no credentials/query/fragment"));}}}
        let client=reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).build().map_err(std::io::Error::other)?;
        Ok(Self{logins:Mutex::new(HashMap::new()),sessions:Mutex::new(HashMap::new()),accounts:Mutex::new(HashMap::new()),brain,origin,client})
    }
    fn cookie(&self,name:&str,value:String,seconds:i64)->Cookie<'static>{Cookie::build(name.to_owned(),value).path("/").http_only(true).secure(self.origin.starts_with("https://")).same_site(SameSite::Lax).max_age(actix_web::cookie::time::Duration::seconds(seconds)).finish()}
    pub fn write_allowed(&self,req:&HttpRequest)->bool{
        req.headers().get("Origin").and_then(|v|v.to_str().ok())==Some(self.origin.as_str()) || (req.headers().get("Origin").is_none()&&req.headers().get("Sec-Fetch-Site").and_then(|v|v.to_str().ok())==Some("same-origin"))
    }
    async fn session(&self,req:&HttpRequest)->Option<Session>{
        let cookie=req.cookie("mosh_desk_account")?;
        let mut sessions=self.sessions.lock().await;sessions.retain(|_,s|s.expires>Instant::now());
        sessions.get(&hash(cookie.value())).cloned()
    }
    pub async fn scoped(&self,req:&HttpRequest,base:&AppState)->Result<web::Data<AppState>,String>{
        let session=self.session(req).await.ok_or("Continue with GitHub")?;
        // Check server revocation/expiry before serving *any* account data.
        let response=self.client.get(format!("{}/auth/me",self.brain)).bearer_auth(&session.token).send().await.map_err(|_|"Account server unavailable; retry shortly")?;
        if !response.status().is_success(){self.sessions.lock().await.retain(|_,s|s.token!=session.token);return Err("Session expired. Continue with GitHub again".into());}
        let mut accounts=self.accounts.lock().await;
        if let Some(state)=accounts.get(&session.account.id){
            state.storage.set_identity(&session.account.login,&format!("Bearer {}",session.token)).await;
            return Ok(state.clone());
        }
        let root=base.storage.data_dir.join("accounts").join(&session.account.id);
        let storage=DeskStorage::init(root.clone(),root.join("agents"),base.storage.registry_dir.clone()).await.map_err(|_|"Could not open your private workspace")?;
        storage.set_identity(&session.account.login,&format!("Bearer {}",session.token)).await;
        storage.set_account_brain(&self.brain).await;
        let state=web::Data::new(AppState{storage,hosted:false,port:base.port,neon:crate::neon::NeonState::new(),wall:crate::wall::DeskWall::new()});
        accounts.insert(session.account.id.clone(),state.clone());Ok(state)
    }
}
fn failure(text:&str)->HttpResponse{HttpResponse::BadRequest().insert_header(("Cache-Control","no-store")).json(json!({"error":text}))}

/// Why the sign-in cookie was not there, in terms the person can act on.
///
/// The two loopback spellings are separate cookie domains, so starting a login on one and
/// finishing it on the other is the overwhelmingly common cause -- and it fails at the very
/// last step, after GitHub has already authenticated. Naming both spellings is the whole fix.
pub fn sign_in_cookie_missing(origin:&str)->String{
    let other=if origin.contains("127.0.0.1"){origin.replace("127.0.0.1","localhost")}
        else if origin.contains("localhost"){origin.replace("localhost","127.0.0.1")}
        else{return "This browser did not send the sign-in cookie. Start again at the same address, in the same browser, with cookies enabled.".to_string()};
    format!("This browser did not send the sign-in cookie. It is set for the address you start on, and localhost and 127.0.0.1 are different addresses to a browser: start the sign-in from {origin} and finish it there, or open {other} instead and start again.")
}
#[get("/auth/login")]
async fn login(auth:web::Data<Auth>)->HttpResponse{
    let browser=random();let state=random();let verifier=random();
    let mut logins=auth.logins.lock().await;logins.retain(|_,l|l.expires>Instant::now());
    if logins.len()>=2048{return failure("Too many pending sign-ins");}
    let mut url=match reqwest::Url::parse(&format!("{}/auth/github",auth.brain)){Ok(u)=>u,Err(_)=>return failure("Invalid account server configuration")};
    url.query_pairs_mut().append_pair("return_to",&format!("{}/auth/callback",auth.origin)).append_pair("challenge",&hash(&verifier)).append_pair("desk_state",&state);
    logins.insert(hash(&browser),Login{expires:Instant::now()+Duration::from_secs(600),verifier,state});
    HttpResponse::Found().cookie(auth.cookie("mosh_desk_login",browser,600)).insert_header(("Location",url.to_string())).insert_header(("Cache-Control","no-store")).insert_header(("Referrer-Policy","no-referrer")).finish()
}
#[derive(Deserialize)]
struct Callback{code:Option<String>,state:Option<String>}
#[get("/auth/callback")]
async fn callback(req:HttpRequest,auth:web::Data<Auth>,q:web::Query<Callback>)->HttpResponse{
    // Two different faults used to share one sentence here: no cookie at all, and a cookie
    // whose login is gone. The first is almost always a host disagreement -- a cookie set for
    // `localhost` is never sent to `127.0.0.1`, because a browser's jar is keyed by host and not
    // by port -- so say that, rather than sending someone to retry a login that cannot work.
    let Some(cookie)=req.cookie("mosh_desk_login")else{
        return failure(&sign_in_cookie_missing(&auth.origin));
    };
    let Some(pending_login)=auth.logins.lock().await.remove(&hash(cookie.value()))else{
        log::warn!("desk sign-in refused: a sign-in cookie was present but matches no pending login (expired after 10 minutes, or already used)");
        return failure("This sign-in has expired or was already used. Start again from the desk's sign-in button.");
    };
    if pending_login.expires<=Instant::now(){
        log::warn!("desk sign-in refused: the pending login expired before the callback arrived");
        return failure("This sign-in took too long and expired. Start again from the desk's sign-in button.");
    }
    if q.state.as_deref()!=Some(&pending_login.state){
        // Not a secret in the log -- it is the desk's own random value, and whoever is reading
        // logs already has the session. Printing both sides distinguishes "the brain sent back a
        // different flow" from "the browser dropped the query".
        log::warn!("desk sign-in refused: state mismatch (expected {:?}, got {:?})",pending_login.state,q.state);
        return failure("The sign-in came back for a different attempt. Start again from the desk's sign-in button.");
    }
    let Some(code)=q.code.as_ref().filter(|s|s.len()==64)else{
        log::warn!("desk sign-in refused: the brain returned no usable code (did GitHub report a cancellation?)");
        return failure("No authorization code came back. Start again from the desk's sign-in button, and approve the GitHub prompt.");
    };
    let result=async{
        let value:Value=auth.client.post(format!("{}/auth/exchange",auth.brain)).json(&json!({"code":code,"verifier":pending_login.verifier})).send().await.map_err(|_|"Account server unavailable")?.error_for_status().map_err(|_|"Login expired; retry with GitHub")?.json().await.map_err(|_|"Invalid login response")?;
        let token=value["token"].as_str().filter(|s|s.len()==64).ok_or("Invalid account session")?.to_owned();
        let account:Account=serde_json::from_value(value["account"].clone()).map_err(|_|"Invalid account identity")?;
        // Server UUID, never arbitrary filesystem paths.
        if Uuid::parse_str(&account.id).is_err(){return Err("Invalid account ID");}
        Ok((token,account))
    }.await;
    let (token,account)=match result{Ok(v)=>v,Err(e)=>return failure(e)};
    let browser=random();let mut sessions=auth.sessions.lock().await;sessions.retain(|_,s|s.expires>Instant::now()&&s.account.id!=account.id);sessions.insert(hash(&browser),Session{expires:Instant::now()+Duration::from_secs(604800),token,account});
    HttpResponse::Found().cookie(auth.cookie("mosh_desk_account",browser,604800)).cookie(auth.cookie("mosh_desk_login",String::new(),0)).insert_header(("Location","/")).insert_header(("Cache-Control","no-store")).insert_header(("Referrer-Policy","no-referrer")).finish()
}
#[get("/auth/me")]
async fn me(req:HttpRequest,auth:web::Data<Auth>)->HttpResponse{
    if disabled(){return HttpResponse::Ok().json(json!({"development_mode":true}));}
    match auth.session(&req).await{Some(s)=>HttpResponse::Ok().insert_header(("Cache-Control","no-store")).json(json!({"account":s.account})),None=>HttpResponse::Unauthorized().finish()}
}
#[post("/auth/logout")]
async fn logout(req:HttpRequest,auth:web::Data<Auth>)->HttpResponse{
    if !auth.write_allowed(&req){return HttpResponse::Forbidden().finish();}
    if let Some(cookie)=req.cookie("mosh_desk_account"){
        let session=auth.sessions.lock().await.remove(&hash(cookie.value()));
        if let Some(s)=session{
            let _=auth.client.post(format!("{}/auth/logout",auth.brain)).bearer_auth(&s.token).send().await;
            // Drop account memory/capabilities when this account signs out.
            if let Some(state)=auth.accounts.lock().await.remove(&s.account.id){
                state.neon.revoke_all().await;
                state.storage.set_identity("","").await;
            }
        }
    }
    HttpResponse::Ok().cookie(auth.cookie("mosh_desk_account",String::new(),0)).insert_header(("Cache-Control","no-store")).json(json!({"signed_out":true}))
}
pub fn routes(c:&mut web::ServiceConfig){c.service(login).service(callback).service(me).service(logout);}

/// The request gate: rejects unauthenticated callers and scopes each one to their own
/// workspace. Lives here rather than with the routes because it is auth policy.
pub async fn gate(
    mut req: actix_web::dev::ServiceRequest,
    next: actix_web::middleware::Next<impl actix_web::body::MessageBody + 'static>,
) -> Result<actix_web::dev::ServiceResponse<actix_web::body::BoxBody>, actix_web::Error> {
    let public=matches!(req.path(),"/health"|"/api/desk/build") || req.path().starts_with("/auth/");
    if !disabled() && !public{
        let Some(auth)=req.app_data::<web::Data<Auth>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        if !matches!(*req.method(),actix_web::http::Method::GET|actix_web::http::Method::HEAD|actix_web::http::Method::OPTIONS)&&!auth.write_allowed(req.request()) {
            // A write from another origin, or with no origin at all, is the signature of a
            // cross-site attempt. It is refused before it reaches a handler, so the audit entry
            // written here is the only trace it will leave.
            if let Some(base)=req.app_data::<web::Data<AppState>>().cloned(){
                base.storage.audit("request.write", storage::Outcome::Denied, req.path(), "cross-origin write refused before the handler").await;
            }
            return Ok(req.into_response(HttpResponse::Forbidden().json(json!({"error":"Same-origin account request required"}))));
        }
        let Some(base)=req.app_data::<web::Data<AppState>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        match auth.scoped(req.request(),&base).await{
            Ok(state)=>{let mut data=actix_web::dev::Extensions::new();data.insert(state);req.add_data_container(std::rc::Rc::new(data));},
            Err(error)=>{
                if req.path()=="/"{return Ok(req.into_response(HttpResponse::Ok().insert_header(("Cache-Control","no-store")).content_type("text/html; charset=utf-8").body(include_str!("../../../shared/login.html").replace("__LOGIN_URL__","/auth/login"))));}
                return Ok(req.into_response(HttpResponse::Unauthorized().insert_header(("Cache-Control","no-store")).json(json!({"error":error,"login_url":"/auth/login"}))));
            }
        }
    }
    let mut response=next.call(req).await?.map_into_boxed_body();
    if !disabled(){
        response.headers_mut().insert(actix_web::http::header::CACHE_CONTROL,actix_web::http::header::HeaderValue::from_static("no-store"));
        response.headers_mut().insert(actix_web::http::header::REFERRER_POLICY,actix_web::http::header::HeaderValue::from_static("no-referrer"));
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_missing_cookie_message_names_the_other_spelling() {
        let local=sign_in_cookie_missing("http://localhost:3000");
        assert!(local.contains("127.0.0.1:3000"), "{local}");
        let loopback=sign_in_cookie_missing("http://127.0.0.1:3000");
        assert!(loopback.contains("localhost:3000"), "{loopback}");
        assert!(!local.to_lowercase().contains("expired"));
    }

    #[test]
    fn a_hosted_desk_gets_a_message_that_invents_nothing() {
        let hosted=sign_in_cookie_missing("https://desk.example");
        assert!(!hosted.contains("localhost"), "{hosted}");
        assert!(!hosted.contains("127.0.0.1"), "{hosted}");
        assert!(hosted.contains("cookies enabled"), "{hosted}");
    }
}
