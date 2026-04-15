use crate::http_parser::Request;
use std::sync::Mutex;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use lazy_static::lazy_static;
use uuid::Uuid;

lazy_static! {
    static ref USERS: Mutex<HashMap<String, UserRecord>> = Mutex::new(HashMap::new());
    
    static ref COMMENTS: Mutex<Vec<CommentData>> = Mutex::new(Vec::new());
}

#[derive(Deserialize)]
struct AuthRequest {
    username: String,
    password: String,
}

#[derive(Clone)] 
struct UserRecord {
    password: String,
    token: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct CommentData {
    username: String,
    content: String,
}

fn make_resp(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        status, body.len(), body
    )
}

fn resp_ok(msg: &str) -> String {
    make_resp("200 OK", msg)
}

pub fn resp_err(status: &str, msg: &str) -> String {
    make_resp(status, &format!(r#"{{"error": "{}"}}"#, msg))
}

pub fn handle_register(req: &Request) -> String {
    if req.method != "POST" { return resp_err("405 Method Not Allowed", "Only POST"); }

    let content_type = req.headers.get("content-type").map(|s| s.as_str()).unwrap_or("");
    let form: AuthRequest = if content_type.contains("application/json") {
        match req.parse_json() {
            Ok(d) => d,
            Err(_) => return resp_err("400 Bad Request", "Invalid JSON format"),
        }
    } else if content_type.contains("application/x-www-form-urlencoded") {
        let map = req.parse_form(); 
        
        let username = map.get("username").cloned().unwrap_or_default();
        let password = map.get("password").cloned().unwrap_or_default();

        if username.is_empty() || password.is_empty() {
             return resp_err("400 Bad Request", "Missing username or password");
        }

        AuthRequest { username, password }
    } else {
        return resp_err("415 Unsupported Media Type", "Content-Type must be json or form");
    };

    let mut db = USERS.lock().unwrap();
    if db.contains_key(&form.username) {
        return resp_err("409 Conflict", "User already exists");
    }
    let new_token = Uuid::new_v4().to_string();
    db.insert(
        form.username.clone(),
        UserRecord {
            password: form.password,
            token: new_token.clone(),
        }
    );
    println!("User registered: {} with token: {}", form.username, new_token);

    resp_ok(&format!(r#"{{"status": "registered", "token": "{}"}}"#, new_token))
}

pub fn handle_login(req: &Request) -> String {
    if req.method != "POST" { return resp_err("405 Method Not Allowed", "Only POST"); }

    let content_type = req.headers.get("content-type").map(|s| s.as_str()).unwrap_or("");
    let form: AuthRequest = if content_type.contains("application/json") {
        match req.parse_json() {
            Ok(d) => d,
            Err(_) => return resp_err("400 Bad Request", "Invalid JSON format"),
        }
    } else if content_type.contains("application/x-www-form-urlencoded") {
        let map = req.parse_form(); 
        
        let username = map.get("username").cloned().unwrap_or_default();
        let password = map.get("password").cloned().unwrap_or_default();

        if username.is_empty() || password.is_empty() {
            return resp_err("400 Bad Request", "Missing username or password");
        }

        AuthRequest { username, password }
    } else {
        return resp_err("415 Unsupported Media Type", "Content-Type must be json or form");
    };

    let db = USERS.lock().unwrap();
    
    if let Some(record) = db.get(&form.username) {
        if record.password == form.password {
            return resp_ok(&format!(r#"{{"status": "success", "token": "{}"}}"#, record.token));
        }
    }
    
    resp_err("401 Unauthorized", "Invalid credentials")
}

pub fn handle_comment(req: &Request) -> String {
    let auth_header = req.headers.get("authorization").map(|v| v.as_str());
    if auth_header.is_none() {
        return resp_err("401 Unauthorized", "Missing Authorization header");
    }
    let input_token = auth_header.unwrap();
    let mut current_user = String::new();
    {
        let db = USERS.lock().unwrap();
        for (username, record) in db.iter() {
            if record.token == input_token {
                current_user = username.clone();
                break;
            }
        }
    }

    if current_user.is_empty() {
        return resp_err("403 Forbidden", "Invalid Token");
    }

    match req.method.as_str() {
        "GET" => {
            let db = COMMENTS.lock().unwrap();
            let json = serde_json::to_string(&*db).unwrap_or("[]".to_string());
            resp_ok(&json)
        },

        "POST" => {
            #[derive(Deserialize)]
            struct NewComment { content: String }
            
            let content_type = req.headers.get("content-type").map(|s| s.as_str()).unwrap_or("");
            let new_comment: NewComment = if content_type.contains("application/json") {
                match req.parse_json() {
                    Ok(p) => p,
                    Err(_) => return resp_err("400 Bad Request", "Invalid JSON"),
                }
            } else if content_type.contains("application/x-www-form-urlencoded") {
                let map = req.parse_form();

                let content = map.get("content").cloned().unwrap_or_default();

                if content.is_empty() {
                    return resp_err("400 Bad Request", "Missing content");
                }

                NewComment { content }
            } else {
                return resp_err("415 Unsupported Media Type", "Content-Type must be json or form");
            };

            let mut comments = COMMENTS.lock().unwrap();

            println!("[HANDLER] Saving comment: {:?}", new_comment.content);
            
            comments.push(CommentData {
                username: current_user,
                content: new_comment.content,
            });

            resp_ok(r#"{"status": "comment added"}"#)
        },
        _ => resp_err("405 Method Not Allowed", "Method not supported"),
    }
}

pub fn resp_not_found() -> String {
    resp_err("404 Not Found", "Resource not found")
}
