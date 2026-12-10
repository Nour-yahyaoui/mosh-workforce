//! Which desk callbacks this server will send a login back to.
//!
//! The value is where the browser is sent with a login code in it, so the list is exact: no
//! prefix, no pattern, nothing inferred from a `Host` header. Everything here exists because that
//! exactness is invisible from the outside -- a refusal used to be a bare `400`, which cannot
//! tell an unset variable from an address that is merely absent from the list, and those have
//! different fixes.

use crate::auth::validate_url;

/// `NAME=value` pasted into a value box is a `NAME=NAME=value` variable, not a mistake worth
/// refusing over.
///
/// Every hosting console has two fields, a name and a value, and the line this project's docs
/// print for people to copy is `MOSH_DESK_CALLBACK_URLS=http://...`. Pasting the whole line into
/// the value box is the obvious thing to do and it produces a list whose first entry is the
/// variable's own name -- so the comparison never matches and the refusal reads as though the
/// server is ignoring a value that is visibly correct.
///
/// Accepting and stripping the redundant prefix costs nothing: a value genuinely beginning with
/// that text is not a URL, and this is the only place it is read.
pub fn strip_name(value:&str)->&str {
    let trimmed=value.trim_start();
    match trimmed.strip_prefix("MOSH_DESK_CALLBACK_URLS") {
        Some(rest)=>rest.trim_start_matches(['=',' ','\t']),
        None=>trimmed,
    }
}

pub fn desk_callback(return_to:&str,var:impl Fn(&str)->Option<String>)->Result<(),String> {
    if let Err(problem)=validate_url(return_to) {
        return Err(format!("The desk's callback address is not acceptable: {problem}"));
    }
    // The hosted desk's own callback is a property of the product, not of the operator's
    // environment: a deployment that has not restated its address in an environment file still
    // has to sign its own users in. It is one exact URL, compared like the rest of the list.
    let operator=var("MOSH_DESK_CALLBACK_URLS").map(|raw|strip_name(&raw).to_string()).unwrap_or_default();
    if operator.trim().is_empty() {
        log::warn!("desk sign-in: MOSH_DESK_CALLBACK_URLS is unset; only the hosted callback and loopback are allowed");
    }
    let mut configured=operator;
    for builtin in [mosh_security::HOSTED_DESK_CALLBACK] {
        if !configured.split(',').any(|entry| entry.trim()==builtin) {
            if !configured.is_empty() { configured.push(','); }
            configured.push_str(builtin);
        }
    }
    if configured.split(',').any(|entry| entry.trim()==return_to) {
        return Ok(());
    }
    // Not a secret: it is the address the browser is already on. Printing both sides turns a
    // silent refusal into an obvious one -- usually a loopback spelling, or a port.
    log::warn!("desk sign-in refused: {return_to:?} is not in MOSH_DESK_CALLBACK_URLS ({configured:?})");
    Err(format!("Desk callback is not allowlisted by the server. It allows {configured:?}, not {return_to:?}."))
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for the environment, so the decision is testable without one.
    fn env<'a>(pairs:&'a [(&'a str,&'a str)])->impl Fn(&str)->Option<String>+'a {
        move |name|pairs.iter().find(|(k,_)|*k==name).map(|(_,v)|v.to_string())
    }

    fn allows(return_to:&str,vars:&[(&str,&str)])->Result<(),String> {
        desk_callback(return_to,env(vars))
    }

    #[test]
    fn an_allowlisted_desk_callback_is_accepted(){
        let ok=allows("http://localhost:3000/auth/callback",&[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")]);
        assert!(ok.is_ok(),"{ok:?}");
    }

    #[test]
    fn both_loopback_spellings_are_accepted_when_both_are_listed(){
        let vars=[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback,http://127.0.0.1:3000/auth/callback")];
        assert!(allows("http://localhost:3000/auth/callback",&vars).is_ok());
        assert!(allows("http://127.0.0.1:3000/auth/callback",&vars).is_ok());
        let padded=[("MOSH_DESK_CALLBACK_URLS"," http://localhost:3000/auth/callback , http://127.0.0.1:3000/auth/callback ")];
        assert!(allows("http://127.0.0.1:3000/auth/callback",&padded).is_ok());
    }

    /// A hosted deployment ships without an environment file to edit, so its own callback has to
    /// work with nothing configured — and nothing else may, however the address is spelled.
    #[test]
    fn the_hosted_callback_works_without_being_configured(){
        let hosted=allows(mosh_security::HOSTED_DESK_CALLBACK,&[]);
        assert!(hosted.is_ok(),"{hosted:?}");
        let refused=allows("https://mosh-workforce.vercel.app.evil.example/auth/callback",&[]);
        assert!(refused.is_err(),"a lookalike host must not be allow-listed by a suffix");
        let stray=allows("https://other.example/auth/callback",&[]).expect_err("unlisted");
        assert!(stray.contains("not allowlisted"),"{stray}");
    }

    #[test]
    fn a_mismatch_prints_both_sides(){
        let refused=allows("http://localhost:3001/auth/callback",&[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")]).expect_err("mismatch");
        assert!(refused.contains("3001"),"{refused}");
        assert!(refused.contains("3000"),"{refused}");
    }

    #[test]
    fn the_allowlist_is_exact_and_cannot_be_widened_by_a_prefix(){
        let vars=[("MOSH_DESK_CALLBACK_URLS","http://localhost:3000/auth/callback")];
        for wrong in ["http://localhost:3000/auth/callback/evil","http://localhost:3000/auth/callback?x=1","http://evil.example/auth/callback","https://localhost:3000/auth/callback"]{
            assert!(allows(wrong,&vars).is_err(),"{wrong} was accepted");
        }
    }

    #[test]
    fn an_address_that_is_not_https_or_loopback_http_is_refused_before_the_list(){
        for wrong in ["http://desk.example/auth/callback","file:///etc/passwd","http://u:p@localhost:3000/auth/callback"]{
            let refused=allows(wrong,&[("MOSH_DESK_CALLBACK_URLS",wrong)]).expect_err(wrong);
            assert!(refused.contains("not acceptable"),"{wrong}: {refused}");
        }
    }

    #[test]
    fn a_name_pasted_into_the_value_box_still_works(){
        // The exact configuration that produced `It allows "MOSH_DESK_CALLBACK_URLS=http://..."`
        // in a refusal: the key was pasted with the value, into the value field.
        let vars=[("MOSH_DESK_CALLBACK_URLS","MOSH_DESK_CALLBACK_URLS=http://localhost:3000/auth/callback,http://127.0.0.1:3000/auth/callback")];
        assert!(allows("http://localhost:3000/auth/callback",&vars).is_ok(),"localhost");
        assert!(allows("http://127.0.0.1:3000/auth/callback",&vars).is_ok(),"127.0.0.1");
    }

    #[test]
    fn the_stripping_is_narrow_enough_to_leave_real_values_alone(){
        assert_eq!(strip_name("http://localhost:3000/auth/callback"),"http://localhost:3000/auth/callback");
        assert_eq!(strip_name("  http://localhost:3000/auth/callback"),"http://localhost:3000/auth/callback");
        assert_eq!(strip_name("MOSH_DESK_CALLBACK_URLS="),"");
        assert_eq!(strip_name("MOSH_DESK_CALLBACK_URLS"),"");
        assert_eq!(strip_name("MOSH_DESK_CALLBACK_URLS = http://a.example/cb"),"http://a.example/cb");
        assert_eq!(strip_name("MOSH_ALLOWED_ORIGINS=http://a.example"),"MOSH_ALLOWED_ORIGINS=http://a.example");
    }

    #[test]
    fn a_pasted_name_with_no_value_is_unset_rather_than_a_list_of_nothing(){
        assert!(allows("http://localhost:3000/auth/callback",&[("MOSH_DESK_CALLBACK_URLS","MOSH_DESK_CALLBACK_URLS=")]).is_err());
    }
}
