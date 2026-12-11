//! Shared helpers for HTTP tests: a test server, a raw HTTP client, and a
//! minimal JSON parser so assertions check real values, not substrings.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use matara_server::app::App;
use matara_server::http::{self, Request};

pub fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Arc::new(App::new());
    let handler = Arc::new(move |request: &Request| app.handle(request));
    thread::spawn(move || http::serve(listener, handler));
    addr
}

/// Sends one request and returns (status, body).
pub fn send(addr: SocketAddr, method: &str, path: &str, form: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).unwrap();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{form}",
        form.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, body.to_owned())
}

/// Sends a request that must succeed and parses the JSON body.
pub fn json(addr: SocketAddr, method: &str, path: &str, form: &str) -> Json {
    let (status, body) = send(addr, method, path, form);
    assert!(
        (200..300).contains(&status),
        "{method} {path} -> {status}: {body}"
    );
    Json::parse(&body)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    List(Vec<Json>),
    Map(BTreeMap<String, Json>),
}

impl Json {
    pub fn parse(input: &str) -> Json {
        let chars: Vec<char> = input.chars().collect();
        let mut pos = 0;
        let value = parse_value(&chars, &mut pos);
        skip_ws(&chars, &mut pos);
        assert_eq!(pos, chars.len(), "trailing data in JSON");
        value
    }

    /// Follows a path of keys and list indexes, e.g. `"sessions.0.scores"`.
    pub fn at(&self, path: &str) -> &Json {
        path.split('.').fold(self, |value, key| match value {
            Json::Map(map) => map
                .get(key)
                .unwrap_or_else(|| panic!("missing key `{key}` in {path}")),
            Json::List(list) => &list[key.parse::<usize>().unwrap()],
            other => panic!("cannot index {other:?} with `{key}`"),
        })
    }

    pub fn has(&self, key: &str) -> bool {
        matches!(self, Json::Map(map) if map.contains_key(key))
    }

    pub fn int(&self) -> i64 {
        match self {
            Json::Num(n) => *n,
            other => panic!("not a number: {other:?}"),
        }
    }

    pub fn str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            other => panic!("not a string: {other:?}"),
        }
    }

    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(list) => list,
            other => panic!("not a list: {other:?}"),
        }
    }
}

fn skip_ws(c: &[char], pos: &mut usize) {
    while *pos < c.len() && c[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_value(c: &[char], pos: &mut usize) -> Json {
    skip_ws(c, pos);
    match c[*pos] {
        '{' => {
            *pos += 1;
            let mut map = BTreeMap::new();
            skip_ws(c, pos);
            if c[*pos] == '}' {
                *pos += 1;
                return Json::Map(map);
            }
            loop {
                skip_ws(c, pos);
                let Json::Str(key) = parse_value(c, pos) else {
                    panic!("bad key")
                };
                skip_ws(c, pos);
                assert_eq!(c[*pos], ':');
                *pos += 1;
                map.insert(key, parse_value(c, pos));
                skip_ws(c, pos);
                *pos += 1;
                if c[*pos - 1] == '}' {
                    return Json::Map(map);
                }
            }
        }
        '[' => {
            *pos += 1;
            let mut list = Vec::new();
            skip_ws(c, pos);
            if c[*pos] == ']' {
                *pos += 1;
                return Json::List(list);
            }
            loop {
                list.push(parse_value(c, pos));
                skip_ws(c, pos);
                *pos += 1;
                if c[*pos - 1] == ']' {
                    return Json::List(list);
                }
            }
        }
        '"' => {
            *pos += 1;
            let mut s = String::new();
            while c[*pos] != '"' {
                if c[*pos] == '\\' {
                    *pos += 1;
                    match c[*pos] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'u' => {
                            let hex: String = c[*pos + 1..*pos + 5].iter().collect();
                            s.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap());
                            *pos += 4;
                        }
                        other => s.push(other),
                    }
                } else {
                    s.push(c[*pos]);
                }
                *pos += 1;
            }
            *pos += 1;
            Json::Str(s)
        }
        't' => {
            *pos += 4;
            Json::Bool(true)
        }
        'f' => {
            *pos += 5;
            Json::Bool(false)
        }
        'n' => {
            *pos += 4;
            Json::Null
        }
        _ => {
            let start = *pos;
            while *pos < c.len() && (c[*pos] == '-' || c[*pos].is_ascii_digit()) {
                *pos += 1;
            }
            Json::Num(c[start..*pos].iter().collect::<String>().parse().unwrap())
        }
    }
}
