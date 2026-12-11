//! End-to-end tests over real HTTP: the server is started on a free port and
//! driven like a browser would drive it.

mod common;

use common::{send, start_server};

/// Extracts the string value of the first `"key":"…"` after `after`.
fn string_after(json: &str, after: &str, key: &str) -> Option<String> {
    let start = json.find(after)? + after.len();
    let rest = &json[start..];
    let needle = format!("\"{key}\":\"");
    let begin = rest.find(&needle)? + needle.len();
    let end = rest[begin..].find('"')?;
    Some(rest[begin..begin + end].to_owned())
}

fn session_id(body: &str) -> String {
    string_after(body, "\"session\":{", "id").unwrap()
}

#[test]
fn serves_the_web_interface() {
    let addr = start_server();
    let (status, body) = send(addr, "GET", "/", "");
    assert_eq!(status, 200);
    assert!(body.contains("MÄTARA"));
    assert_eq!(send(addr, "GET", "/app.js", "").0, 200);
    assert_eq!(send(addr, "GET", "/app.css", "").0, 200);
    assert_eq!(send(addr, "GET", "/missing", "").0, 404);
}

#[test]
fn catalog_lists_the_mathematics_engine_and_topic() {
    let addr = start_server();
    let (status, body) = send(addr, "GET", "/api/catalog", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"id\":\"mathematics\""));
    assert!(body.contains("\"id\":\"equivalent-fractions\""));
    assert!(body.contains("Lgr22"));
}

#[test]
fn invalid_requests_are_rejected_with_clear_errors() {
    let addr = start_server();
    let start = |form: &str| send(addr, "POST", "/api/sessions", form);

    let (status, body) =
        start("student=Sara&grade=12&subject=mathematics&topic=equivalent-fractions");
    assert_eq!(status, 400);
    assert!(body.contains("grade"), "{body}");
    assert_eq!(
        start("student=&grade=6&subject=mathematics&topic=equivalent-fractions").0,
        400
    );
    assert_eq!(
        start("student=Sara&grade=6&subject=language&topic=x").0,
        404
    );
    assert_eq!(
        start("student=Sara&grade=6&subject=mathematics&topic=algebra").0,
        400
    );
    assert_eq!(start("student=Sara&grade=6").0, 400);
    assert_eq!(start("student=%ZZ").0, 400);

    assert_eq!(send(addr, "GET", "/api/sessions/nope", "").0, 404);
    assert_eq!(send(addr, "DELETE", "/api/sessions", "").0, 405);
    assert_eq!(send(addr, "GET", "/api/unknown", "").0, 404);

    let (status, body) =
        start("student=Sara&grade=6&subject=mathematics&topic=equivalent-fractions");
    assert_eq!(status, 201);
    let id = session_id(&body);
    assert_eq!(
        send(addr, "GET", &format!("/api/sessions/{id}/report"), "").0,
        409
    );
    // Answering before the first question is shown is rejected.
    let (status, _) = send(
        addr,
        "POST",
        &format!("/api/sessions/{id}/respond"),
        "item=D1&answer=a",
    );
    assert_eq!(status, 400);
}

#[test]
fn complete_learning_journey_over_http() {
    let addr = start_server();
    // Arabic name, URL-encoded, to exercise Unicode handling.
    let (status, body) = send(
        addr,
        "POST",
        "/api/sessions",
        "student=%D8%B3%D8%A7%D8%B1%D8%A9&grade=6&subject=mathematics&topic=equivalent-fractions",
    );
    assert_eq!(status, 201, "{body}");
    assert!(body.contains("سارة"));
    let id = session_id(&body);

    let mut body = body;
    let mut kinds = Vec::new();
    for _ in 0..300 {
        if body.contains("\"complete\":true") {
            break;
        }
        let kind = string_after(&body, "\"screen\":{", "kind").unwrap();
        kinds.push(kind.clone());
        let (status, next) = if kind == "question" {
            let item = string_after(&body, "\"item\":{", "id").unwrap();
            let format = string_after(&body, "\"item\":{", "format").unwrap();
            // A student guessing: always the first option or a small number.
            let answer = match format.as_str() {
                "choice" | "multi" => "a",
                "fraction" => "1%2F2",
                _ => "1",
            };
            send(
                addr,
                "POST",
                &format!("/api/sessions/{id}/respond"),
                &format!("item={item}&answer={answer}"),
            )
        } else {
            send(addr, "POST", &format!("/api/sessions/{id}/advance"), "")
        };
        assert_eq!(status, 200, "{next}");
        body = next;
    }
    assert!(body.contains("\"complete\":true"), "journey did not finish");
    for kind in ["info", "question", "summary", "lesson"] {
        assert!(kinds.iter().any(|k| k == kind), "never saw {kind}");
    }

    let (status, report) = send(addr, "GET", &format!("/api/sessions/{id}/report"), "");
    assert_eq!(status, 200);
    assert!(report.contains("\"mastery_results\""));
    assert!(report.contains("\"rule\""));
    assert!(report.contains("Ingen AI-modell"));
    // Guessing does not produce mastery of the topic.
    let overall = string_after(&report, "\"overall\":{", "id").unwrap();
    assert_ne!(overall, "mastered");

    let (status, dashboard) = send(
        addr,
        "GET",
        "/api/dashboard?student=%D8%B3%D8%A7%D8%B1%D8%A9",
        "",
    );
    assert_eq!(status, 200);
    assert!(dashboard.contains(&id));
    assert!(dashboard.contains("\"report\":{"));
}
