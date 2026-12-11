use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ALL_37_ROUTES: [(&str, &str); 37] = [
    ("/", "index.html"),
    ("/404", "404.html"),
    ("/path", "path/index.html"),
    ("/what-i-learned", "what-i-learned/index.html"),
    ("/dad", "dad/index.html"),
    ("/wku", "wku/index.html"),
    ("/interest", "interest/index.html"),
    ("/software", "software/index.html"),
    ("/evidence", "evidence/index.html"),
    ("/atlas", "atlas/index.html"),
    ("/symphony", "symphony/index.html"),
    ("/symphony/first", "symphony/first/index.html"),
    ("/symphony/workflow", "symphony/workflow/index.html"),
    ("/symphony/map", "symphony/map/index.html"),
    ("/scholar", "scholar/index.html"),
    ("/scholar/omega", "scholar/omega/index.html"),
    ("/works", "works/index.html"),
    ("/works/atlas-symphony", "works/atlas-symphony/index.html"),
    ("/works/atlas-harness", "works/atlas-harness/index.html"),
    ("/works/mobdev-panel-arena", "works/mobdev-panel-arena/index.html"),
    ("/works/defiantmob", "works/defiantmob/index.html"),
    ("/works/beltbrain", "works/beltbrain/index.html"),
    ("/works/dhg-hive", "works/dhg-hive/index.html"),
    ("/works/foundations-2025", "works/foundations-2025/index.html"),
    ("/works/aien", "works/aien/index.html"),
    ("/works/aegis", "works/aegis/index.html"),
    ("/works/research", "works/research/index.html"),
    ("/atlas-symphony", "atlas-symphony/index.html"),
    ("/atlas-harness", "atlas-harness/index.html"),
    ("/mobdev-panel-arena", "mobdev-panel-arena/index.html"),
    ("/defiantmob", "defiantmob/index.html"),
    ("/beltbrain", "beltbrain/index.html"),
    ("/dhg-hive", "dhg-hive/index.html"),
    ("/foundations-2025", "foundations-2025/index.html"),
    ("/aien", "aien/index.html"),
    ("/aegis", "aegis/index.html"),
    ("/research", "research/index.html"),
];

const ROOT_STATIC_FIXTURES: [(&str, &[u8]); 8] = [
    ("CNAME", b"www.drakestapleton.com\n"),
    (".nojekyll", b"\n"),
    (
        "favicon.svg",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\"/></svg>",
    ),
    ("og.png", b"\x89PNG\r\n\x1a\nMOCK_OG_PNG_FIXTURE"),
    (
        "og-card.svg",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 630\"><title>OG</title></svg>",
    ),
    (
        "llms.txt",
        b"# Drake Stapleton\n/works\n/scholar\n/scholar/omega\n/dad\n",
    ),
    ("robots.txt", b"User-agent: *\nAllow: /\nSitemap: https://www.drakestapleton.com/sitemap.xml\n"),
    (
        "sitemap.xml",
        b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>https://www.drakestapleton.com/</loc></url></urlset>",
    ),
];

struct TempFixtureDir {
    path: PathBuf,
}

impl TempFixtureDir {
    fn new(prefix: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("{prefix}_{pid}_{nanos}"));
        fs::create_dir_all(&path).expect("failed to create temp DIST_DIR");
        Self { path }
    }
}

impl Drop for TempFixtureDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct ServerGuard {
    child: Child,
    _dist_dir: TempFixtureDir,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct HttpResponse {
    status: u16,
    body: Vec<u8>,
}

fn populate_temp_dist() -> TempFixtureDir {
    let dir = TempFixtureDir::new("site_server_routes_dist");

    for (route, rel_path) in ALL_37_ROUTES {
        let file_path = dir.path.join(rel_path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).expect("failed to create route directory");
        }
        let html = format!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Route {route}</title></head><body><div id=\"root\"><div class=\"site-shell\"><main data-fixture-route=\"{route}\">Fixture for {route}</main></div></div></body></html>"
        );
        fs::write(&file_path, html).expect("failed to write route fixture");
    }

    for (name, bytes) in ROOT_STATIC_FIXTURES {
        fs::write(dir.path.join(name), bytes).expect("failed to write root static fixture");
    }

    fs::create_dir_all(dir.path.join("assets")).unwrap();
    fs::create_dir_all(dir.path.join("images")).unwrap();
    fs::create_dir_all(dir.path.join("js")).unwrap();
    fs::write(dir.path.join("assets/style.css"), b"body { color: #111; }\n").unwrap();
    fs::write(dir.path.join("js/live-ticker.js"), b"console.log('ticker');\n").unwrap();
    fs::write(dir.path.join("images/aien-avatar-poster.webp"), b"RIFF0000WEBP").unwrap();

    dir
}

fn parse_port_from_line(line: &str) -> Option<u16> {
    let idx = line.find("http://")?;
    let after = &line[idx + "http://".len()..];
    let token = after.split_whitespace().next()?.trim_end_matches('/');
    let (_, port_str) = token.rsplit_once(':')?;
    let port: u16 = port_str.parse().ok()?;
    (port > 0).then_some(port)
}

fn decode_chunked_body(mut raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(pos) = raw.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = std::str::from_utf8(&raw[..pos]).unwrap_or("").trim();
        let size_hex = size_line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(size_hex, 16) else {
            break;
        };
        raw = &raw[pos + 2..];
        if chunk_len == 0 {
            break;
        }
        if raw.len() < chunk_len {
            out.extend_from_slice(raw);
            break;
        }
        out.extend_from_slice(&raw[..chunk_len]);
        raw = &raw[chunk_len..];
        if raw.starts_with(b"\r\n") {
            raw = &raw[2..];
        }
    }
    out
}

fn http_get(port: u16, path: &str) -> HttpResponse {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .unwrap_or_else(|e| panic!("failed to connect to {addr} for {path}: {e}"));
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();

    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).unwrap();

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).unwrap();

    let header_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("malformed HTTP response for {path}"));
    let head = std::str::from_utf8(&buf[..header_end]).expect("HTTP headers must be UTF-8");
    let mut lines = head.lines();
    let status_line = lines.next().expect("missing HTTP status line");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("invalid HTTP status line for {path}: {status_line}"));

    let is_chunked = lines.any(|l| {
        let lower = l.to_ascii_lowercase();
        lower.starts_with("transfer-encoding:") && lower.contains("chunked")
    });

    let raw_body = &buf[header_end + 4..];
    let body = if is_chunked {
        decode_chunked_body(raw_body)
    } else {
        raw_body.to_vec()
    };

    HttpResponse { status, body }
}

fn start_site_server() -> (ServerGuard, u16) {
    let dist_dir = populate_temp_dist();
    let bin = env!("CARGO_BIN_EXE_site-server");
    let mut child = Command::new(bin)
        .env("PORT", "0")
        .env("DIST_DIR", &dist_dir.path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("failed to spawn {bin}: {e}"));

    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");

    let (tx, rx) = mpsc::channel::<String>();
    let tx_err = tx.clone();

    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let _ = tx.send(format!("OUT: {line}"));
        }
    });
    thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines().map_while(Result::ok) {
            let _ = tx_err.send(format!("ERR: {line}"));
        }
    });

    let deadline = Instant::now() + Duration::from_secs(15);
    let mut logs = Vec::new();
    let mut bound_port = None;

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining.min(Duration::from_millis(200))) {
            Ok(line) => {
                logs.push(line.clone());
                if let Some(port) = parse_port_from_line(&line) {
                    bound_port = Some(port);
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Ok(Some(status)) = child.try_wait() {
                    panic!(
                        "site-server exited early with status {status}\nLogs:\n{}",
                        logs.join("\n")
                    );
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    let port = bound_port.unwrap_or_else(|| {
        let _ = child.kill();
        let _ = child.wait();
        panic!(
            "timed out waiting for site-server to log bound PORT=0 address\nLogs:\n{}",
            logs.join("\n")
        );
    });

    (
        ServerGuard {
            child,
            _dist_dir: dist_dir,
        },
        port,
    )
}

#[test]
fn server_serves_all_routes_root_static_files_apis_and_404() {
    let (_guard, port) = start_site_server();

    // 1. /api/health
    let health = http_get(port, "/api/health");
    assert_eq!(health.status, 200, "/api/health must return 200");
    let health_str = String::from_utf8_lossy(&health.body);
    assert!(
        health_str.contains("\"status\":\"ok\"") || health_str.contains("\"status\": \"ok\""),
        "unexpected /api/health body: {health_str}"
    );

    // 2. /api/live/telemetry
    let telemetry = http_get(port, "/api/live/telemetry");
    assert_eq!(telemetry.status, 200, "/api/live/telemetry must return 200");
    let telemetry_str = String::from_utf8_lossy(&telemetry.body);
    assert!(
        telemetry_str.contains("system_memory_total_mb") && telemetry_str.contains("124608"),
        "unexpected /api/live/telemetry body: {telemetry_str}"
    );

    // 3. All 37 HTML routes
    for (route, _) in ALL_37_ROUTES {
        let resp = http_get(port, route);
        let body = String::from_utf8_lossy(&resp.body);
        if route == "/404" {
            assert!(
                resp.status == 200 || resp.status == 404,
                "route /404 returned unexpected status {}",
                resp.status
            );
        } else {
            assert_eq!(resp.status, 200, "route {route} did not return 200");
        }
        let expected_marker = format!("Fixture for {route}");
        assert!(
            body.contains(&expected_marker),
            "route {route} body missing '{expected_marker}': {body}"
        );
        assert!(
            body.contains("/js/live-ticker.js"),
            "route {route} missing server-injected /js/live-ticker.js"
        );
    }

    // 4. All 7 root static files requested explicitly by specification
    for (name, expected_bytes) in ROOT_STATIC_FIXTURES {
        if name == ".nojekyll" {
            continue;
        }
        let req_path = format!("/{name}");
        let resp = http_get(port, &req_path);
        assert_eq!(resp.status, 200, "static file {req_path} did not return 200");
        assert_eq!(
            resp.body.as_slice(),
            expected_bytes,
            "static file {req_path} content mismatch"
        );
    }

    // 5. Subdirectory static mounts (/assets, /js)
    let css = http_get(port, "/assets/style.css");
    assert_eq!(css.status, 200);
    assert_eq!(css.body, b"body { color: #111; }\n");

    let ticker = http_get(port, "/js/live-ticker.js");
    assert_eq!(ticker.status, 200);
    assert_eq!(ticker.body, b"console.log('ticker');\n");

    // 6. Missing route returns 404 with 404 page body
    let missing = http_get(port, "/definitely-does-not-exist-route");
    assert_eq!(missing.status, 404, "missing route must return 404");
    let missing_body = String::from_utf8_lossy(&missing.body);
    assert!(
        missing_body.contains("Fixture for /404"),
        "404 response should serve /404 HTML page, got: {missing_body}"
    );
}
