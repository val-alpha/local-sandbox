use std::{env, path::PathBuf};

pub struct Config {
    pub host: String,
    pub port: u16,
    pub token: String,
    pub root: PathBuf,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let token = env::var("MCP_TOKEN")
            .map_err(|_| "MCP_TOKEN is required.".to_string())?
            .trim()
            .to_string();
        if token.is_empty() {
            return Err("MCP_TOKEN is required.".to_string());
        }

        let root = env::var("SANDBOX_ROOT")
            .map_err(|_| "SANDBOX_ROOT is required.".to_string())?
            .trim()
            .to_string();
        if root.is_empty() {
            return Err("SANDBOX_ROOT is required.".to_string());
        }

        let host = env::var("MCP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        if !["127.0.0.1", "localhost", "::1"].contains(&host.as_str()) {
            return Err(
                "MCP_HOST must be a loopback address: 127.0.0.1, localhost, or ::1.".to_string(),
            );
        }

        let port = env::var("MCP_PORT")
            .unwrap_or_else(|_| "8787".to_string())
            .parse::<u16>()
            .map_err(|_| "MCP_PORT must be an integer between 0 and 65535.".to_string())?;

        Ok(Self {
            host,
            port,
            token,
            root: PathBuf::from(root),
        })
    }
}
