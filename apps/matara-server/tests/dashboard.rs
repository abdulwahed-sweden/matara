//! Regression tests for the student dashboard: every number and status must
//! come from real stored session data, and only explicit actions create
//! sessions.

mod common;

use std::net::SocketAddr;

use common::{Json, json, send, start_server};

const START: &str = "grade=6&subject=mathematics&topic=equivalent-fractions";

fn start(addr: SocketAddr, student: &str) -> String {
    json(
        addr,
        "POST",
        "/api/sessions",
        &format!("student={student}&{START}"),
    )
    .at("session.id")
    .str()
    .to_owned()
}

fn dashboard(addr: SocketAddr, student: &str) -> Json {
    json(
        addr,
        "GET",
        &format!("/api/dashboard?student={student}"),
        "",
    )
}

/// Answers the initial assessment with exactly two correct answers
/// (D1 and D2), the other eight wrong.
fn answer_initial_with_two_correct(addr: SocketAddr, id: &str) -> Json {
    json(addr, "POST", &format!("/api/sessions/{id}/advance"), "");
    let answers = [
        ("D1", "a"),
        ("D2", "a"),
        ("D3", "1%2F2"),
        ("D4", "1"),
        ("D5", "1%2F2"),
        ("D6", "a"),
        ("D7", "1"),
        ("D8", "b"),
        ("D9", "a"),
        ("D10", "1"),
    ];
    let mut last = Json::Null;
    for (item, answer) in answers {
        last = json(
            addr,
            "POST",
            &format!("/api/sessions/{id}/respond"),
            &format!("item={item}&answer={answer}"),
        );
    }
    last
}

#[test]
fn completion_and_score_are_reported_separately() {
    let addr = start_server();
    let id = start(addr, "Lina");

    // Partway through: answered count only, no running score.
    json(addr, "POST", &format!("/api/sessions/{id}/advance"), "");
    json(
        addr,
        "POST",
        &format!("/api/sessions/{id}/respond"),
        "item=D1&answer=a",
    );
    let partial = dashboard(addr, "Lina");
    let scores = partial.at("sessions.0.scores.initial");
    assert_eq!(scores.at("answered").int(), 1);
    assert_eq!(scores.at("total").int(), 10);
    assert_eq!(scores.at("correct"), &Json::Null);

    // Remaining nine answers (only D2 correct).
    for (item, answer) in [
        ("D2", "a"),
        ("D3", "1%2F2"),
        ("D4", "1"),
        ("D5", "1%2F2"),
        ("D6", "a"),
        ("D7", "1"),
        ("D8", "b"),
        ("D9", "a"),
        ("D10", "1"),
    ] {
        json(
            addr,
            "POST",
            &format!("/api/sessions/{id}/respond"),
            &format!("item={item}&answer={answer}"),
        );
    }
    let board = dashboard(addr, "Lina");
    let session = board.at("sessions.0");
    let initial = session.at("scores.initial");
    assert_eq!(
        initial.at("answered").int(),
        10,
        "completion: 10/10 answered"
    );
    assert_eq!(initial.at("correct").int(), 2, "score: 2/10 correct");
    assert_eq!(initial.at("total").int(), 10);
    // The progress counter is completion, and agrees with `answered`.
    assert_eq!(session.at("progress.done").int(), 10);
    // The engine's own summary states the same score.
    let summary = json(addr, "GET", &format!("/api/sessions/{id}"), "");
    assert!(summary.at("screen.title.sv").str().contains("2 av 10"));
    assert_eq!(summary.at("screen.scores.initial"), initial);
}

#[test]
fn completed_session_scores_are_consistent_everywhere() {
    let addr = start_server();
    let id = start(addr, "Omar");
    answer_initial_with_two_correct(addr, &id);

    // Finish the session, guessing in practice and the final assessment.
    let mut screen = json(addr, "GET", &format!("/api/sessions/{id}"), "")
        .at("screen")
        .clone();
    for _ in 0..300 {
        if screen.at("complete") == &Json::Bool(true) {
            break;
        }
        let next = if screen.at("kind").str() == "question" {
            let item = screen.at("item.id").str().to_owned();
            let answer = match screen.at("item.format").str() {
                "choice" | "multi" => "a",
                "fraction" => "1%2F2",
                _ => "1",
            };
            json(
                addr,
                "POST",
                &format!("/api/sessions/{id}/respond"),
                &format!("item={item}&answer={answer}"),
            )
        } else {
            json(addr, "POST", &format!("/api/sessions/{id}/advance"), "")
        };
        screen = next.at("screen").clone();
    }
    assert_eq!(screen.at("complete"), &Json::Bool(true));

    let report = json(addr, "GET", &format!("/api/sessions/{id}/report"), "");
    let board = dashboard(addr, "Omar");
    let session = board.at("sessions.0");

    // One source of truth: report, dashboard report, and live scores agree.
    for phase in ["initial", "final"] {
        assert_eq!(report.at(phase), session.at(&format!("report.{phase}")));
        assert_eq!(report.at(phase), session.at(&format!("scores.{phase}")));
    }
    assert_eq!(report.at("initial.correct").int(), 2);
    assert_eq!(report.at("initial.answered").int(), 10);

    let objectives = report.at("objectives").list();
    let mut initial_sum = 0;
    let mut final_sum = 0;
    for row in objectives {
        // Exactly one mastery status, and it is the MasteryResult's.
        assert!(
            !row.has("before"),
            "objective rows must not carry a second status"
        );
        assert_eq!(row.at("status.id").str(), row.at("result.status").str());
        initial_sum += row.at("initial.correct").int();
        final_sum += row.at("final.correct").int();
    }
    assert_eq!(initial_sum, report.at("initial.correct").int());
    assert_eq!(final_sum, report.at("final.correct").int());
}

#[test]
fn status_labels_mean_the_same_in_swedish_and_arabic() {
    let addr = start_server();
    let id = start(addr, "Noor");
    answer_initial_with_two_correct(addr, &id);
    let mut screen = json(addr, "GET", &format!("/api/sessions/{id}"), "")
        .at("screen")
        .clone();
    while screen.at("complete") != &Json::Bool(true) {
        let next = if screen.at("kind").str() == "question" {
            let item = screen.at("item.id").str().to_owned();
            let answer = match screen.at("item.format").str() {
                "choice" | "multi" => "a",
                "fraction" => "1%2F2",
                _ => "1",
            };
            json(
                addr,
                "POST",
                &format!("/api/sessions/{id}/respond"),
                &format!("item={item}&answer={answer}"),
            )
        } else {
            json(addr, "POST", &format!("/api/sessions/{id}/advance"), "")
        };
        screen = next.at("screen").clone();
    }
    let report = json(addr, "GET", &format!("/api/sessions/{id}/report"), "");
    let expected = [
        ("mastered", "Behärskas", "متقَن"),
        ("developing", "Delvis", "متقَن جزئيًا"),
        ("not-mastered", "Inte ännu", "غير متقَن بعد"),
        (
            "insufficient-evidence",
            "För lite underlag",
            "أدلة غير كافية",
        ),
    ];
    let mut statuses = vec![report.at("overall")];
    statuses.extend(
        report
            .at("objectives")
            .list()
            .iter()
            .map(|row| row.at("status")),
    );
    for status in statuses {
        let id = status.at("id").str();
        let (_, sv, ar) = expected.iter().find(|(e, _, _)| *e == id).unwrap();
        assert_eq!(status.at("label.sv").str(), *sv, "{id}");
        assert_eq!(status.at("label.ar").str(), *ar, "{id}");
    }
}

#[test]
fn only_an_explicit_start_creates_a_session() {
    let addr = start_server();
    let id = start(addr, "Sami");
    assert_eq!(dashboard(addr, "Sami").at("sessions").list().len(), 1);

    // Everything the browser does on refresh, navigation, language switch,
    // and report viewing is a read and must not create sessions.
    for _ in 0..3 {
        assert_eq!(send(addr, "GET", "/", "").0, 200);
        assert_eq!(send(addr, "GET", "/app.js", "").0, 200);
        assert_eq!(send(addr, "GET", "/api/catalog", "").0, 200);
        assert_eq!(send(addr, "GET", &format!("/api/sessions/{id}"), "").0, 200);
        assert_eq!(
            send(addr, "GET", &format!("/api/sessions/{id}/report"), "").0,
            409
        );
        dashboard(addr, "Sami");
    }
    // Progressing within the session does not create sessions either.
    json(addr, "POST", &format!("/api/sessions/{id}/advance"), "");
    json(
        addr,
        "POST",
        &format!("/api/sessions/{id}/respond"),
        "item=D1&answer=a",
    );
    let board = dashboard(addr, "Sami");
    assert_eq!(board.at("sessions").list().len(), 1);
    assert_eq!(board.at("sessions.0.session.id").str(), id);

    // An explicit new session adds exactly one, and keeps the first.
    let second = start(addr, "Sami");
    let board = dashboard(addr, "Sami");
    let ids: Vec<&str> = board
        .at("sessions")
        .list()
        .iter()
        .map(|s| s.at("session.id").str())
        .collect();
    assert_eq!(ids, [id.as_str(), second.as_str()]);
    assert!(board.at("sessions.0.session.started_at").int() > 0);
    // Other students' sessions are not mixed in.
    assert_eq!(dashboard(addr, "Lina").at("sessions").list().len(), 0);
}
