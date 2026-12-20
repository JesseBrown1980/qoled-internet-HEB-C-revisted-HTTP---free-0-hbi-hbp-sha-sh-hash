//! Socket-level check of the Z2 pixel/tag entanglement routes on HTTP-0.
#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread;

fn get(path: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local only");
    let addr = listener.local_addr().expect("local socket");
    let task = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("incoming socket");
        let state = vec![1u8; hebc::N];
        hebc::server::handle_client(stream, &state, 0, "z2-entanglement", 0, 0)
            .expect("HTTP-0 request");
    });
    let mut connection = TcpStream::connect(addr).expect("connect local");
    connection
        .write_all(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
        .expect("send GET");
    connection.shutdown(Shutdown::Write).expect("close request");
    let mut response = String::new();
    connection.read_to_string(&mut response).expect("read body");
    task.join().expect("handle request");
    response
}

#[test]
fn receipt_route_serves_the_exact_native_receipt() {
    let r = get("/ent/z2");
    assert!(r.starts_with("HTTP/1.1 200 OK"));
    assert!(r.contains(&hebc::z2ent::receipt()));
    assert!(r.contains("S_topo_bits=-1"));
    assert!(r.contains("S_topo_confined=0|S_topo_pixels=0"));
    assert!(r.contains("BRUTE_FORCE|L=2|orbit=8|regions_agree=255|verdict=MEASURED_PASS"));
    assert!(r.contains("continuum_mass_gap=OPEN"));
}

#[test]
fn contract_route_states_scope() {
    let c = get("/ent/z2/contract");
    assert!(c.starts_with("HTTP/1.1 200 OK"));
    assert!(c.contains("bonds=Gauss_law"));
    assert!(c.contains("SU2=NOT_TESTED"));
}
