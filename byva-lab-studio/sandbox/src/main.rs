use local_sandbox_mcp::{config::Config, server};

fn main() {
    dotenvy::dotenv().ok();
    let result = Config::from_env().and_then(server::run);
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
