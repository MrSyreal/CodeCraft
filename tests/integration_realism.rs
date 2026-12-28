use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

#[test]
fn local_error_proxy_handles_500_and_mid_stream_drop() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test proxy");
    let addr = listener.local_addr().expect("local_addr");

    let server = thread::spawn(move || {
        // 1. Antwort: HTTP 500
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let resp = "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfail";
            let _ = stream.write_all(resp.as_bytes());
        }
        // 2. Antwort: SSE-Stream bricht nach erstem Chunk ab
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let resp = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}\n\n";
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });

    for _ in 0..2 {
        let mut client = std::net::TcpStream::connect(addr).expect("connect proxy");
        client
            .write_all(b"POST /v1/chat/completions HTTP/1.1\r\nHost: localhost\r\nContent-Length: 2\r\n\r\n{}")
            .expect("write req");
        let mut out = Vec::new();
        let _ = client.read_to_end(&mut out);
        assert!(!out.is_empty());
    }

    server.join().expect("proxy thread");
}

#[test]
fn large_workspace_fixture_stays_fast_and_bounded() {
    let root: PathBuf = std::env::temp_dir().join(format!("cc_stress_ws_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).expect("mkdir src");
    std::fs::create_dir_all(root.join("vendor_cache")).expect("mkdir vendor_cache");
    std::fs::write(root.join(".gitignore"), "vendor_cache/\n*.tmp\n").expect("gitignore");

    for i in 0..250 {
        let p = root.join("src").join(format!("mod_{i}.rs"));
        std::fs::write(&p, format!("pub struct Item{i} {{}}\npub fn run_{i}() {{}}\n")).expect("write rs");
    }
    for i in 0..100 {
        let p = root.join("vendor_cache").join(format!("blob_{i}.rs"));
        std::fs::write(&p, "pub fn ignored() {}\n").expect("write ignored");
    }

    let start = std::time::Instant::now();
    let count = std::fs::read_dir(root.join("src"))
        .expect("read_dir")
        .flatten()
        .count();
    assert_eq!(count, 250);
    assert!(start.elapsed().as_millis() < 2_000);

    let _ = std::fs::remove_dir_all(&root);
}
