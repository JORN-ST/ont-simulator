use ont_simulator::{DEFAULT_SERIAL, model};
use serde_json::Value;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn accept(listener: &TcpListener) -> TcpStream {
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        match listener.accept() {
            Ok((s, _)) => {
                s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                return s;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                thread::sleep(Duration::from_millis(10))
            }
            Err(e) => panic!("mock accept: {e}"),
        }
    }
}

fn request(s: &mut TcpStream) -> (String, Vec<u8>) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    let (end, len) = loop {
        let n = s.read(&mut tmp).unwrap();
        assert!(n > 0, "client closed early");
        buf.extend_from_slice(&tmp[..n]);
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let headers = std::str::from_utf8(&buf[..i]).unwrap();
            let len = headers
                .lines()
                .find_map(|line| {
                    let (k, v) = line.split_once(':')?;
                    if k.eq_ignore_ascii_case("content-length") {
                        v.trim().parse::<usize>().ok()
                    } else {
                        None
                    }
                })
                .expect("Content-Length");
            break (i + 4, len);
        }
        assert!(buf.len() < 32768);
    };
    while buf.len() < end + len {
        let n = s.read(&mut tmp).unwrap();
        assert!(n > 0);
        buf.extend_from_slice(&tmp[..n]);
    }
    let head = std::str::from_utf8(&buf[..end])
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    (head, buf[end..end + len].to_vec())
}

fn reply(s: &mut TcpStream, status: &str, body: &str) {
    // Deliberately separate headers and body to exercise the transport.
    write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .unwrap();
    s.write_all(body.as_bytes()).unwrap();
}

fn fixture(reject: bool) -> (u16, thread::JoinHandle<()>) {
    let ln = TcpListener::bind("127.0.0.1:0").unwrap();
    ln.set_nonblocking(true).unwrap();
    let port = ln.local_addr().unwrap().port();
    let h = thread::spawn(move || {
        let mut s = accept(&ln);
        let (path, body) = request(&mut s);
        assert!(path.starts_with("POST /api/model-values "));
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["device"], DEFAULT_SERIAL);
        assert_eq!(
            value["values"].as_object().unwrap().len(),
            model::PARAM_COUNT
        );
        reply(&mut s, "200 OK", "{}");
        drop(s);
        let mut s = accept(&ln);
        let (path, body) = request(&mut s);
        assert!(path.starts_with("POST /cwmp "));
        let xml = String::from_utf8(body).unwrap();
        assert!(xml.contains(DEFAULT_SERIAL));
        assert!(xml.contains("<cwmp:Inform>"));
        if reject {
            reply(&mut s, "403 Forbidden", "rejected");
            return;
        }
        reply(
            &mut s,
            "200 OK",
            &format!(
                "<soap:Envelope><soap:Header><cwmp:ID>{DEFAULT_SERIAL}</cwmp:ID></soap:Header><soap:Body><cwmp:InformResponse/></soap:Body></soap:Envelope>"
            ),
        );
        drop(s);
        let mut s = accept(&ln);
        let (path, body) = request(&mut s);
        assert!(path.starts_with("POST /api/telemetry "));
        let t: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(t["device"], DEFAULT_SERIAL);
        assert!(t["fec_errors"].is_u64());
        reply(&mut s, "200 OK", "{}");
    });
    (port, h)
}

fn cli(port: u16) -> std::process::Output {
    let binary = std::env::var_os("ONT_SIM_TEST_BINARY")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_ont-simulator").into());
    let mut command = if let Some(runner) = std::env::var_os("ONT_SIM_TEST_RUNNER") {
        let mut c = Command::new(runner);
        c.arg(&binary);
        c
    } else {
        Command::new(binary)
    };
    command
        .args([
            "-port",
            &port.to_string(),
            "--iterations",
            "1",
            "--timeout",
            "3",
        ])
        .output()
        .unwrap()
}

#[test]
fn one_real_cli_cycle_against_local_acs() {
    let (port, h) = fixture(false);
    let output = cli(port);
    h.join().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("InformResponse validated"));
}

#[test]
fn rejected_inform_is_failure() {
    let (port, h) = fixture(true);
    let output = cli(port);
    h.join().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("HTTP 403"));
}
