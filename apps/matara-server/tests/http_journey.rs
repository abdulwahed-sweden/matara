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
    let intro = common::Json::parse(&body);

    let mut body = body;
    let mut kinds = Vec::new();
    let mut lesson = None;
    for _ in 0..300 {
        if body.contains("\"complete\":true") {
            break;
        }
        let payload = common::Json::parse(&body);
        let kind = payload.at("screen.kind").str();
        kinds.push(kind.to_owned());
        if kind == "lesson" {
            lesson = Some(payload.clone());
        }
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
    let report_json = common::Json::parse(&report);
    let curriculum = report_json.at("curriculum");
    let lesson = lesson.unwrap();
    assert_eq!(curriculum, intro.at("screen.curriculum"));
    assert_eq!(curriculum, lesson.at("screen.lesson.curriculum"));
    assert_eq!(
        curriculum.at("requirement.ref.source_id"),
        curriculum.at("source.id")
    );
    assert_eq!(
        curriculum.at("requirement.ref.revision"),
        curriculum.at("source.revision")
    );
    assert_eq!(curriculum.at("source.revision").str(), "14");
    assert_eq!(curriculum.at("source.authority").str(), "Skolverket");
    assert!(curriculum.at("source.url").str().ends_with("&v=14"));
    assert_eq!(
        curriculum.at("requirement.ref.locator").str(),
        "Centralt innehåll › I årskurs 4–6 › Taluppfattning och tals användning › 1"
    );
    assert_eq!(
        curriculum.at("requirement.excerpt").str(),
        "Rationella tal, däribland negativa tal, och deras egenskaper samt hur talen kan delas upp och användas."
    );

    let objectives = intro.at("screen.objectives").list();
    let sections = lesson.at("screen.lesson.sections").list();
    let rows = report_json.at("objectives").list();
    assert_eq!(objectives.len(), 5);
    assert_eq!(sections.len(), objectives.len());
    assert_eq!(rows.len(), objectives.len());
    for ((objective, section), row) in objectives.iter().zip(sections).zip(rows) {
        assert_eq!(row.at("objective"), objective);
        assert_eq!(row.at("result.objective"), objective.at("ref"));
        assert_eq!(section.at("objective"), objective.at("id"));
        let mapping = objective.at("curriculum_mapping");
        assert_eq!(section.at("curriculum_mapping"), mapping);
        assert_eq!(mapping.at("requirement"), curriculum.at("requirement.ref"));
        for language in ["sv", "ar"] {
            let interpretation = mapping.at(&format!("interpretation.{language}")).str();
            assert!(!interpretation.is_empty());
        }
    }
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
