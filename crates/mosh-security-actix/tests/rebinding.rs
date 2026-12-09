//! A request is judged by the name it was addressed to, not by the name it claims.
//!
//! This drives the real middleware through a real Actix app with a real `Host` header. The
//! attack: an attacker's DNS name resolves to this server, the victim's browser connects to it,
//! and the browser sends `Host: rebind.evil` and `Origin: http://rebind.evil` together. Both
//! headers agreeing is not evidence of anything — the attacker wrote both.
//!
//! Before this check, that request reached the handlers. The assertions below are the ones
//! that would have caught it.

use actix_web::{test, web, App, HttpResponse};
use mosh_security::profile::{Declaration, Profile, Runtime};
use mosh_security::Origins;
use mosh_security_actix::{apply, Boundary, PathLimits};

fn boundary(bind: &str, port: u16, declared: &str) -> web::Data<Boundary> {
    let runtime = Runtime::declare(Declaration {
        bind: bind.to_string(),
        port,
        auth_disabled: false,
        // A declaration carries the parse result, not a parsed list: an operator typo is
        // reported by the refusal rather than by this test unwrapping it.
        origins: Origins::parse("https://mosh.example"),
        trusted_proxy: false,
    })
    .expect("a safe declaration");
    // A wildcard bind is the hostile case: this is where a foreign Host must be refused.
    assert_eq!(runtime.profile, Profile::Hosted);
    web::Data::new(Boundary {
        runtime,
        limiter: std::sync::Mutex::new(
            mosh_security::RateLimit::from_env(|_| None).expect("limiter"),
        ),
        scripts: mosh_security_actix::PageScripts::Inline,
        limited: PathLimits::new(&[]),
        allowed_headers: "content-type",
        hosts: mosh_security::Hosts::new(bind, port, declared),
    })
}

async fn body_of(host: &str, path: &str) -> (u16, String) {
    let data = boundary("0.0.0.0", 8080, "mosh.example");
    let app = test::init_service(
        App::new()
            .app_data(data)
            .wrap(actix_web::middleware::from_fn(apply))
            .route(path, web::post().to(|| async { HttpResponse::Ok().body("reached") })),
    )
    .await;
    let req = test::TestRequest::post().uri(path).insert_header(("Host", host)).to_request();
    let res = test::call_service(&app, req).await;
    let status = res.status().as_u16();
    let body = test::read_body(res).await;
    (status, String::from_utf8_lossy(&body).to_string())
}

#[actix_web::test]
async fn a_rebound_dns_name_never_reaches_a_handler() {
    for host in ["rebind.evil", "rebind.evil:8080", "mosh.example.evil.com"] {
        let (status, body) = body_of(host, "/api/desk/chats").await;
        assert_eq!(status, 421, "{host} must be refused as misdirected");
        assert!(body.contains("not served here"), "{host} refused with a reason");
        assert!(!body.contains("reached"), "{host} must not reach the handler");
    }
}

#[actix_web::test]
async fn the_declared_name_still_reaches_the_handler() {
    let (status, body) = body_of("mosh.example", "/api/desk/chats").await;
    assert_eq!(status, 200);
    assert_eq!(body, "reached");
}

#[actix_web::test]
async fn a_request_with_no_host_header_is_refused() {
    let data = boundary("0.0.0.0", 8080, "mosh.example");
    let app = test::init_service(
        App::new()
            .app_data(data)
            .wrap(actix_web::middleware::from_fn(apply))
            .route("/x", web::post().to(|| async { HttpResponse::Ok().body("reached") })),
    )
    .await;
    // No Host at all: HTTP/1.1 requires one, so this is either broken or probing.
    let req = test::TestRequest::post().uri("/x").to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status().as_u16(), 421);
}
