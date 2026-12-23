use local_sandbox_mcp::{config::Config, server, stdio, workspace::Workspace};

fn main() {
    dotenvy::dotenv().ok();
    let stdio_mode = std::env::args().any(|arg| arg == "--stdio");
    let result = Config::from_env().and_then(|config| {
        if stdio_mode {
            let workspace = Workspace::new(&config.root)?;
            stdio::run(&workspace)
        } else {
            server::run(config)
        }
    });
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
