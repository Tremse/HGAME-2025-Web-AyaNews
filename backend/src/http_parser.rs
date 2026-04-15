use bytes::BytesMut;
use std::{collections::HashMap, str};
use serde::Deserialize;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub route: String,
    pub queries: HashMap<String, String>,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: String
}

pub enum ParseResult {
    Complete(Request, usize),
    Partial,
    Invalid(usize),
}

impl Request {
    pub fn parse_form(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for pair in self.body.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if !k.is_empty() {
                    map.insert(k.to_string(), v.to_string());
                }
            } else if !pair.is_empty() {
                map.insert(pair.to_string(), "".to_string());
            }
        }
        map
    }

    pub fn parse_json<T: for<'a> Deserialize<'a>>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_str(&self.body)
    }
}

pub fn parse_packet(buffer: &mut BytesMut) -> ParseResult {
    let req_line_end = match buffer.windows(2).position(|w| w == b"\r\n") {
        Some(pos) => pos,
        None => return ParseResult::Partial,
    };

    let req_line_len = req_line_end + 2;
    
    let raw_req_line = match str::from_utf8(&buffer[..req_line_end]) {
        Ok(s) => s,
        Err(_) => return ParseResult::Invalid(req_line_len),
    };

    let (method, route, queries, version) = match parse_reqline(raw_req_line) {
        Some(res) => res,
        None => return ParseResult::Invalid(req_line_len),
    };

    let header_end = match buffer.windows(4).position(|w| w == b"\r\n\r\n") {
        Some(pos) => pos,
        None => return ParseResult::Partial,
    };

    let raw_headers = match str::from_utf8(&buffer[req_line_len..header_end]) {
        Ok(s) => s,
        Err(_) => return ParseResult::Invalid(header_end + 4),
    };
    let headers = parse_headers(raw_headers);

    let body_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let total_len = header_end + 4 + body_length;
    if buffer.len() < total_len {
        return ParseResult::Partial;
    }

    let body_start = header_end + 4;
    let body_end = body_start + body_length;
    let body = str::from_utf8(&buffer[body_start..body_end]).unwrap_or("").to_string();

    ParseResult::Complete(
        Request {
            method,
            route,
            queries,
            version,
            headers,
            body,
        },
        total_len
    )
}

fn parse_headers(raw_headers: &str) -> HashMap<String, String> {
    let lines = raw_headers.lines();
    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(":") {
            if !k.is_empty() {
                headers.insert(
                    k.trim().to_lowercase(), 
                    v.trim().to_string()
                );
            }
        }
    }
    headers
}

fn parse_reqline(raw_req_line: &str) -> Option<(String, String, HashMap<String, String>, String)> {
    let mut raw_req_parts = raw_req_line.split_whitespace();
    let method = raw_req_parts.next()?.to_string();
    let raw_uri = raw_req_parts.next()?;
    let (path, queries) = parse_uri(raw_uri);
    let version = raw_req_parts.next()?.to_string();
    Some((method, path, queries
, version))
}

fn parse_uri(raw_uri: &str) -> (String, HashMap<String, String>) {
    let (path, raw_query) = match raw_uri.split_once("?") {
        Some((p, q)) => (p, q),
        None => (raw_uri, "")
    };

    let mut queries: HashMap<String, String> = HashMap::new();

    if !raw_query.is_empty() {
        for query in raw_query.split("&") {
            if query.is_empty() { continue; }

            let (k, v) = match query.split_once("=") {
                Some((k, v)) => (k, v),
                None => (query, "")
            };

            if !k.is_empty() {
                queries
        .insert(k.to_string(), v.to_string());
            }
        }
    }
    (path.to_string(), queries)
}

