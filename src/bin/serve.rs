#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    use axum::{
        body::Body,
        http::{header, StatusCode, Uri},
        response::Response,
        Router,
    };
    use axum_server::tls_rustls::RustlsConfig;
    use std::net::{IpAddr, SocketAddr};
    use std::path::PathBuf;
    use std::str::FromStr;

    const DIST_DIR: &str = "dist";
    let port: u16 = {
        let addr = SocketAddr::from(([0, 0, 0, 0], 443));
        match tokio::net::TcpListener::bind(addr).await {
            Ok(_) => 443,
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                println!("To bind to port 443 (standard HTTPS), run once:");
                println!("  sudo setcap cap_net_bind_service=+ep {}", std::env::current_exe().unwrap_or_default().display());
                println!("Falling back to port 8080.");
                8080_u16
            }
            Err(_) => 8080_u16,
        }
    };

    let data_dir = {
        let home = if cfg!(target_os = "linux") || cfg!(target_os = "macos") {
            std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
        } else {
            std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string())
        };
        let dir = PathBuf::from(&home).join(".config/climbing-utils");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    };

    let local_ip = local_ip_address::local_ip().unwrap_or(IpAddr::from_str("127.0.0.1").unwrap());

    // Check mkcert is installed
    let mkcert_check = std::process::Command::new("which")
        .arg("mkcert")
        .output();
    if !mkcert_check.is_ok_and(|o| o.status.success()) {
        eprintln!("mkcert not found. Install it first:");
        eprintln!("  sudo apt install mkcert   # Debian/Ubuntu");
        eprintln!("  brew install mkcert       # macOS");
        eprintln!("Then run:  mkcert -install");
        std::process::exit(1);
    }

    // Generate server cert with mkcert if not cached
    let server_cert_path = data_dir.join("server-cert.pem");
    let server_key_path = data_dir.join("server-key.pem");

    if !server_cert_path.exists() || !server_key_path.exists() {
        let args = vec![
            "-key-file".to_string(),
            server_key_path.to_string_lossy().to_string(),
            "-cert-file".to_string(),
            server_cert_path.to_string_lossy().to_string(),
            "localhost".to_string(),
            "127.0.0.1".to_string(),
            local_ip.to_string(),
            "::1".to_string(),
        ];
        let result = std::process::Command::new("mkcert")
            .args(&args)
            .output()
            .expect("failed to run mkcert");
        if !result.status.success() {
            let stderr = String::from_utf8_lossy(&result.stderr);
            eprintln!("mkcert failed: {stderr}");
            std::process::exit(1);
        }
    }

    let tls_config = RustlsConfig::from_pem(
        tokio::fs::read(&server_cert_path).await.unwrap(),
        tokio::fs::read(&server_key_path).await.unwrap(),
    )
    .await
    .unwrap();

    // Find mkcert root CA for the download page
    let mkcert_ca_path = {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let p = PathBuf::from(&home).join(".local/share/mkcert/rootCA.pem");
        if p.exists() { Some(p) } else { None }
    };
    let ca_download_pem = mkcert_ca_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();

    let app = Router::new().fallback(|uri: Uri| async move {
        let path = format!("{}{}", DIST_DIR, uri.path());
        let path = if path.ends_with('/') {
            format!("{}index.html", path)
        } else {
            path
        };

        match tokio::fs::read(&path).await {
            Ok(data) => {
                let ct = content_type(&path);
                Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, ct)
                    .body(Body::from(data))
                    .unwrap()
            }
            Err(_) => match tokio::fs::read_to_string(format!("{DIST_DIR}/index.html")).await {
                Ok(html) => Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                    .body(Body::from(html))
                    .unwrap(),
                Err(_) => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .body(Body::empty())
                    .unwrap(),
            },
        }
    });

    println!();
    println!("Serving:");
    println!("  https://{}:{}/  (other devices)", local_ip, port);
    println!("  https://localhost:{}/ (local)", port);
    println!("  http://{}:{}/ (CA download)", local_ip, 8081);
    println!();
    if mkcert_ca_path.is_some() {
        println!("Trust this CA on each device (one-time):");
        println!("  1. Download CA from http://{}:8081/ca.pem", local_ip);
        println!("  2. Firefox: Settings → Certificates → Import → check \"Trust this CA to identify websites\"");
        println!("  3. Chrome: Settings → Security → Manage certificates → Authorities → Import");
        println!();
    } else {
        println!("Note: mkcert CA not found at ~/.local/share/mkcert/rootCA.pem");
        println!("Run 'mkcert -install' to set up the root CA.");
        println!();
    }
    let https_addr = SocketAddr::from(([0, 0, 0, 0], port));
    let http_addr = SocketAddr::from(([0, 0, 0, 0], 8081));

    let http_app = {
        let local_ip = local_ip.clone();
        let ca_pem = ca_download_pem.clone();
        Router::new().fallback(move |uri: Uri| {
            let local_ip = local_ip.clone();
            let ca_pem = ca_pem.clone();
            async move {
                if uri.path() == "/ca.pem" && !ca_pem.is_empty() {
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "application/x-pem-file")
                        .body(Body::from(ca_pem))
                        .unwrap()
                } else {
                    let html = if ca_pem.is_empty() {
                        format!(
                            r#"<!doctype html><html><body style="font-family:sans-serif;padding:20px">
<h2>Chaos Wall Generator</h2>
<p>HTTPS site: <a href="https://{}:{}/">https://{}:{}/</a></p>
<p>Run 'mkcert -install' on the server first, then refresh this page.</p>
</body></html>"#,
                            local_ip, port, local_ip, port
                        )
                    } else {
                        format!(
                            r#"<!doctype html><html><body style="font-family:sans-serif;padding:20px">
<h2>Chaos Wall Generator</h2>
<p>HTTPS site: <a href="https://{}:{}/">https://{}:{}/</a></p>
<p>Before accessing, <a href="/ca.pem">download the CA cert</a> and install it on this device.</p>
<p>Firefox: Settings → Certificates → Import → check "Trust this CA"</p>
<p>Chrome: Settings → Security → Manage certificates → Authorities → Import</p>
</body></html>"#,
                            local_ip, port, local_ip, port
                        )
                    };
                    Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                        .body(Body::from(html))
                        .unwrap()
                }
            }
        })
    };

    println!(
        "  http://{}:{}/        (CA download + instructions)",
        local_ip, 8081
    );
    println!();

    let http_listener = tokio::net::TcpListener::bind(http_addr).await.unwrap();

    let term = async {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            let mut sigint = signal(SignalKind::interrupt()).unwrap();
            let mut sigterm = signal(SignalKind::terminate()).unwrap();
            tokio::select! {
                _ = sigint.recv() => {},
                _ = sigterm.recv() => {},
            }
        }
        #[cfg(not(unix))]
        {
            tokio::signal::ctrl_c().await.unwrap();
        }
    };

    tokio::select! {
        r = axum_server::bind_rustls(https_addr, tls_config)
            .serve(app.into_make_service()) => { r.unwrap(); }
        r = axum::serve(http_listener, http_app.into_make_service()) => { r.unwrap(); }
        _ = term => {},
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}

fn content_type(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") {
        "text/javascript"
    } else if path.ends_with(".wasm") {
        "application/wasm"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".json") {
        "application/json"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".ico") {
        "image/x-icon"
    } else {
        "application/octet-stream"
    }
}
