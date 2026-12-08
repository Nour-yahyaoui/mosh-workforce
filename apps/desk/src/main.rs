//! Standalone host for the shared Rust workspace.
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    mosh_desk::run().await?;
    Ok(())
}
