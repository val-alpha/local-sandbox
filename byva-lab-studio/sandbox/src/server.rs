use crate::{config::Config, mcp::handle_payload, workspace::Workspace};
use serde_json::{json, Value};
use std::io::Read;
use tiny_http::{Header, Method, Request, Response, Server};

const MAX_BODY_BYTES: usize = 1024 * 1024;

fn respond_text(request: Request, status: u16, text: &str) {
    let _ = request.respond(Response::from_string(text.to_string()).with_status_code(status));
}

fn respond_json(request: Request, status: u16, value: Value) {
    let header = Header::from_bytes("Content-Type", "application/json")
        .expect("static content-type header is valid");
    let _ = request.respond(
        Response::from_string(value.to_string())
            .with_status_code(status)
            .with_header(header),
    );
}

fn handle_request(mut request: Request, workspace: &Workspace, token: &str) {
    let path = request.url().split('?').next().unwrap_or("");
    if path != "/mcp" {
        respond_text(request, 404, "Not found");
        return;
    }

    let expected = format!("Bearer {token}");
    let authorized = request
        .headers()
        .iter()
        .any(|header| header.field.equiv("Authorization") && header.value.as_str() == expected);
    if !authorized {
        respond_text(request, 401, "Unauthorized");
        return;
    }

    if request.method() != &Method::Post {
        respond_text(request, 405, "Method not allowed");
        return;
    }

    let mut body = String::new();
    let read_result = {
        let mut reader = request.as_reader().take(MAX_BODY_BYTES as u64 + 1);
        reader.read_to_string(&mut body)
    };
    if read_result.is_err() || body.len() > MAX_BODY_BYTES {
        respond_json(
            request,
            400,
            json!({
                "jsonrpc": "2.0",
                "error": {"code": -32700, "message": "Invalid request body"},
                "id": null
            }),
        );
        return;
    }

    let payload: Value = match serde_json::from_str(&body) {
        Ok(payload) => payload,
        Err(_) => {
            respond_json(
                request,
                400,
                json!({
                    "jsonrpc": "2.0",
                    "error": {"code": -32700, "message": "Parse error"},
                    "id": null
                }),
            );
            return;
        }
    };

    match handle_payload(workspace, &payload) {
        Some(response) => respond_json(request, 200, response),
        None => respond_text(request, 202, ""),
    }
}

pub fn run(config: Config) -> Result<(), String> {
    let workspace = Workspace::new(&config.root)?;
    let address = if config.host.contains(':') {
        format!("[{}]:{}", config.host, config.port)
    } else {
        format!("{}:{}", config.host, config.port)
    };
    let server = Server::http(&address).map_err(|error| error.to_string())?;

    println!(
        "MCP server listening on http://{}:{}/mcp",
        config.host, config.port
    );
    println!("Workspace root: {}", workspace.root().display());
    println!("Shell tool is not an OS security boundary; see README.md.");

    for request in server.incoming_requests() {
        handle_request(request, &workspace, &config.token);
    }
    Ok(())
}
