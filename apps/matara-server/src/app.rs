//! HTTP API and static web interface.
//!
//! Every student interaction is passed to the [`LearningCoordinator`], which
//! routes it through the engine registry to the responsible engine. This
//! layer only translates between HTTP and the coordinator.

use std::sync::{Mutex, MutexGuard, PoisonError};

use matara_core::contracts::EngineId;
use matara_core::registry::{EngineRegistry, RegistryError};
use matara_core::session::{LearningCoordinator, Session, SessionError, StudentProfile};
use matara_core::value::Value;
use matara_mathematics::MathematicsEngine;

use crate::http::{Request, Response, parse_form};

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const APP_CSS: &str = include_str!("../web/app.css");

pub struct App {
    coordinator: Mutex<LearningCoordinator>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// Creates the application with every available engine registered.
    pub fn new() -> Self {
        let mut registry = EngineRegistry::new();
        registry
            .register(MathematicsEngine::new())
            .expect("engine ids are unique");
        Self {
            coordinator: Mutex::new(LearningCoordinator::new(registry)),
        }
    }

    fn coordinator(&self) -> MutexGuard<'_, LearningCoordinator> {
        self.coordinator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn handle(&self, request: &Request) -> Response {
        match self.route(request) {
            Ok(response) => response,
            Err(error) => error.response(),
        }
    }

    fn route(&self, request: &Request) -> Result<Response, ApiError> {
        let segments: Vec<&str> = request.path.split('/').filter(|s| !s.is_empty()).collect();
        let method = request.method.as_str();
        match (method, segments.as_slice()) {
            ("GET", []) => Ok(Response::new(200, "text/html; charset=utf-8", INDEX_HTML)),
            ("GET", ["app.js"]) => Ok(Response::new(200, "text/javascript; charset=utf-8", APP_JS)),
            ("GET", ["app.css"]) => Ok(Response::new(200, "text/css; charset=utf-8", APP_CSS)),
            ("GET", ["api", "catalog"]) => Ok(ok(self.catalog())),
            ("POST", ["api", "sessions"]) => self.start(&form(&request.body)?),
            ("GET", ["api", "sessions", id]) => {
                let mut coordinator = self.coordinator();
                let screen = coordinator.current(id)?;
                Ok(ok(session_payload(&coordinator, id, screen)))
            }
            ("POST", ["api", "sessions", id, "advance"]) => {
                let mut coordinator = self.coordinator();
                let screen = coordinator.advance(id)?;
                Ok(ok(session_payload(&coordinator, id, screen)))
            }
            ("POST", ["api", "sessions", id, "respond"]) => {
                let form = form(&request.body)?;
                let mut coordinator = self.coordinator();
                let screen =
                    coordinator.respond(id, &field(&form, "item")?, &field(&form, "answer")?)?;
                Ok(ok(session_payload(&coordinator, id, screen)))
            }
            ("GET", ["api", "sessions", id, "report"]) => {
                let coordinator = self.coordinator();
                Ok(ok(coordinator.report(id)?.clone()))
            }
            ("GET", ["api", "dashboard"]) => {
                let student = field(&form(&request.query)?, "student")?;
                Ok(ok(self.dashboard(&student)))
            }
            (_, ["api", ..]) if is_known_api_path(&segments) => {
                Err(ApiError::new(405, "method not allowed"))
            }
            (_, ["api", ..]) => Err(ApiError::new(404, "not found")),
            _ => Ok(Response::new(404, "text/plain; charset=utf-8", "Not found")),
        }
    }

    fn catalog(&self) -> Value {
        let subjects = self
            .coordinator()
            .catalog()
            .into_iter()
            .map(|(identity, topics)| {
                Value::object([
                    ("id", Value::from(identity.id().as_str())),
                    ("name", Value::from(identity.name())),
                    ("domain", Value::from(identity.domain())),
                    ("version", Value::from(identity.version().to_string())),
                    (
                        "topics",
                        topics
                            .get("topics")
                            .cloned()
                            .unwrap_or(Value::List(Vec::new())),
                    ),
                ])
            })
            .collect();
        Value::object([("subjects", Value::List(subjects))])
    }

    fn start(&self, form: &[(String, String)]) -> Result<Response, ApiError> {
        let grade = field(form, "grade")?
            .parse::<u8>()
            .map_err(|_| ApiError::new(400, "grade must be a number between 1 and 9"))?;
        let student = StudentProfile::new(field(form, "student")?, grade)?;
        let engine = EngineId::new(field(form, "subject")?)
            .map_err(|e| ApiError::new(400, &e.to_string()))?;
        let topic = field(form, "topic")?;

        let mut coordinator = self.coordinator();
        let (id, screen) = coordinator.start(student, &engine, &topic)?;
        let payload = session_payload(&coordinator, &id, screen);
        Ok(Response::json(201, payload.to_json()))
    }

    /// A student's overview: every session with its status, and the report
    /// of each completed one.
    fn dashboard(&self, student: &str) -> Value {
        let mut coordinator = self.coordinator();
        let ids: Vec<String> = coordinator
            .sessions_for(student)
            .map(|s| s.id().to_owned())
            .collect();
        let sessions = ids
            .iter()
            .filter_map(|id| {
                let current = coordinator.current(id).ok()?;
                let session = coordinator.session(id)?;
                Some(Value::object([
                    ("session", session_info(session)),
                    (
                        "phase",
                        current.get("phase").cloned().unwrap_or(Value::Null),
                    ),
                    (
                        "phase_label",
                        current.get("phase_label").cloned().unwrap_or(Value::Null),
                    ),
                    (
                        "journey",
                        current.get("journey").cloned().unwrap_or(Value::Null),
                    ),
                    (
                        "progress",
                        current.get("progress").cloned().unwrap_or(Value::Null),
                    ),
                    (
                        "scores",
                        current.get("scores").cloned().unwrap_or(Value::Null),
                    ),
                    (
                        "metrics",
                        current.get("metrics").cloned().unwrap_or(Value::Null),
                    ),
                    ("report", session.report().cloned().into()),
                ]))
            })
            .collect();
        Value::object([
            ("student", Value::from(student)),
            ("sessions", Value::List(sessions)),
        ])
    }
}

fn is_known_api_path(segments: &[&str]) -> bool {
    matches!(
        segments,
        ["api", "catalog" | "sessions" | "dashboard"]
            | ["api", "sessions", _]
            | ["api", "sessions", _, "advance" | "respond" | "report"]
    )
}

fn ok(value: Value) -> Response {
    Response::json(200, value.to_json())
}

fn session_info(session: &Session) -> Value {
    Value::object([
        ("id", Value::from(session.id())),
        ("student", Value::from(session.student().name())),
        ("grade", Value::from(session.student().grade())),
        ("engine", Value::from(session.engine().as_str())),
        ("topic", Value::from(session.topic())),
        ("complete", Value::from(session.is_complete())),
        (
            "started_at",
            Value::Int(i64::try_from(session.started_at()).unwrap_or(i64::MAX)),
        ),
    ])
}

fn session_payload(coordinator: &LearningCoordinator, id: &str, screen: Value) -> Value {
    Value::object([
        ("session", coordinator.session(id).map(session_info).into()),
        ("screen", screen),
    ])
}

fn form(body: &str) -> Result<Vec<(String, String)>, ApiError> {
    parse_form(body).ok_or_else(|| ApiError::new(400, "malformed form data"))
}

fn field(form: &[(String, String)], name: &str) -> Result<String, ApiError> {
    form.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
        .ok_or_else(|| ApiError::new(400, &format!("missing field `{name}`")))
}

#[derive(Debug)]
struct ApiError {
    status: u16,
    message: String,
}

impl ApiError {
    fn new(status: u16, message: &str) -> Self {
        Self {
            status,
            message: message.to_owned(),
        }
    }

    fn response(&self) -> Response {
        let body = Value::object([("error", Value::from(self.message.as_str()))]);
        Response::json(self.status, body.to_json())
    }
}

impl From<SessionError> for ApiError {
    fn from(error: SessionError) -> Self {
        let status = match &error {
            SessionError::InvalidInput(_)
            | SessionError::Unsupported { .. }
            | SessionError::Engine(_) => 400,
            SessionError::UnknownSession(_)
            | SessionError::Registry(RegistryError::UnknownEngine(_)) => 404,
            SessionError::NotComplete | SessionError::Registry(_) => 409,
            SessionError::UnexpectedResponse => 500,
        };
        Self {
            status,
            message: error.to_string(),
        }
    }
}
