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

/// One entry of the list, as a browser would spell it.
///
/// A trailing backslash is how a comma gets escaped in a shell or a `.env` line -- `a\,b` -- and
/// it reached a real deployment that way: the entry was listed, and the comparison still failed,
/// because the value that arrived was `http://localhost:3200/signin/callback\`. A backslash is
/// never part of a URL, so dropping it cannot widen the list.
fn entry(raw:&str)->&str {
    raw.trim().trim_end_matches('\\').trim_end()
}

/// The callbacks this build accepts without an environment variable, plus whatever the operator
/// listed. Exact comparison throughout; nothing is inferred from a prefix or a `Host` header.
///
/// The built-in half is not a convenience. Both addresses it names are fixed by the product --
/// the hosted one by its hostname, the loopback ones by the port in the `Makefile` -- and an
/// environment variable that has to be restated before the first sign-in works is a variable that
/// is wrong on every fresh checkout. `MOSH_DESK_CALLBACK_URLS` stays for the address this build
/// cannot know: a desk, or a workspace, on a hostname of the operator's own.
pub fn desk_callback(return_to:&str,var:impl Fn(&str)->Option<String>)->Result<(),String> {
    if let Err(problem)=validate_url(return_to) {
        return Err(format!("The desk's callback address is not acceptable: {problem}"));
    }
    let operator=var("MOSH_DESK_CALLBACK_URLS").map(|raw|strip_name(&raw).to_string()).unwrap_or_default();
    if operator.trim().is_empty() {
        log::warn!("desk sign-in: MOSH_DESK_CALLBACK_URLS is unset; using the built-in hosted and loopback callbacks");
    }
    // Built-ins are appended rather than assumed, so the refusal can print the whole list it is
    // judging against -- the half that matters when the address is merely misspelt.
    // `String` rather than `&str`: the built-ins outlive the operator's value, and a `Vec` holding
    // both needs one lifetime for the pair.
    let mut allowed:Vec<String>=Vec::new();
    for candidate in operator.split(',').map(entry).filter(|candidate|!candidate.is_empty()) {
        if !allowed.iter().any(|known|known==candidate) { allowed.push(candidate.to_string()); }
    }
    for candidate in mosh_security::builtin_callbacks() {
        if !allowed.iter().any(|known|known==candidate) { allowed.push(candidate.to_string()); }
    }
    if allowed.iter().any(|known|known==return_to) {
        return Ok(());
    }
    // Not a secret: it is the address the browser is already on. Printing both sides turns a
    // silent refusal into an obvious one -- usually a loopback spelling, or a port.
    let listed=allowed.join(",");
    log::warn!("desk sign-in refused: {return_to:?} is not in MOSH_DESK_CALLBACK_URLS ({listed:?})");
    Err(format!("Desk callback is not allowlisted by the server. It allows {listed:?}, not {return_to:?}."))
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
    /// work with nothing configured — and a lookalike, or an unlisted host, still may not.
    #[test]
    fn the_hosted_callback_works_without_being_configured(){
        let hosted=allows(mosh_security::HOSTED_DESK_CALLBACK,&[]);
        assert!(hosted.is_ok(),"{hosted:?}");
        let refused=allows("https://mosh-workforce.vercel.app.evil.example/auth/callback",&[]);
        assert!(refused.is_err(),"a lookalike host must not be allow-listed by a suffix");
        let stray=allows("https://other.example/auth/callback",&[]).expect_err("unlisted");
        assert!(stray.contains("not allowlisted"),"{stray}");
    }

    /// The workspace on a developer's machine must work with nothing configured.
    ///
    /// This is the failure that prompted the change: `make workspace` serves `:3200`, the surface
    /// signs in through its own `/signin/callback`, and that address was only accepted if someone
    /// had added it to `MOSH_DESK_CALLBACK_URLS` first.
    #[test]
    fn the_workspace_callback_works_without_being_configured(){
        for workspace in mosh_security::LOCAL_WORKSPACE_CALLBACKS {
            let ok=allows(workspace,&[]);
            assert!(ok.is_ok(),"{workspace} was refused: {ok:?}");
        }
    }

    /// A trailing backslash on a listed entry, which a shell or a `.env` line produces when it
    /// escapes the comma. It arrived in a live deployment, so it is reproduced here rather than
    /// reasoned about.
    #[test]
    fn a_listed_entry_with_a_trailing_backslash_still_matches(){
        // The exact value from the refusal, backslash and all.
        let listed=[("MOSH_DESK_CALLBACK_URLS",r"http://localhost:3000/auth/callback,http://127.0.0.1:3000/auth/callback, http://localhost:3200/signin/callback\,")];
        let ok=allows("http://localhost:3200/signin/callback",&listed);
        assert!(ok.is_ok(),"{ok:?}");
        // And the desk entries on either side of it are not damaged by the cleanup.
        assert!(allows("http://localhost:3000/auth/callback",&listed).is_ok());
        assert!(allows("http://127.0.0.1:3000/auth/callback",&listed).is_ok());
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
        // `localhost:3000` is a built-in now, so it no longer says anything about the variable.
        // What this still has to prove: a pasted name with an empty value adds no entry, and a
        // list of nothing does not become an entry that matches everything.
        let pasted=[("MOSH_DESK_CALLBACK_URLS","MOSH_DESK_CALLBACK_URLS=")];
        assert!(allows("https://desk.example/auth/callback",&pasted).is_err());
        let empty=[("MOSH_DESK_CALLBACK_URLS"," , ,")];
        assert!(allows("https://desk.example/auth/callback",&empty).is_err());
        assert!(allows("",&empty).is_err(),"an empty callback must not match an empty list");
    }
}
