//! Learning session coordination: the shared general workflow.
//!
//! The coordinator creates student sessions, routes every interaction to the
//! responsible engine through the [`EngineRegistry`], and stores the engine's
//! final mastery report. It is pedagogically neutral: which activity comes
//! next, how answers are judged, how teaching adapts, and when mastery is
//! reached are all decided by the engine.

use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::contracts::{
    Capability, ContractError, EngineId, EngineIdentity, EngineRequest, RequestId, ResponseBody,
    ResponseStatus, WorkflowStage,
};
use crate::registry::{EngineRegistry, RegistryError};
use crate::value::Value;

/// Capabilities and parameter names of the interactive session protocol.
///
/// An engine that declares these capabilities can run student learning
/// sessions. The protocol fixes only how sessions are driven, not what an
/// engine teaches or how it assesses.
pub mod protocol {
    /// Lists the topics an engine can teach.
    pub const LIST_TOPICS: &str = "list-topics";
    /// Starts a session. Parameters: `session`, `student`, `grade`, `topic`.
    pub const START: &str = "start-session";
    /// Returns the current activity without changing state.
    pub const CURRENT: &str = "current-activity";
    /// Moves past a non-question activity, such as a lesson.
    pub const ADVANCE: &str = "advance";
    /// Submits a student answer. Parameters: `item`, `answer`.
    pub const RESPOND: &str = "submit-response";
    /// Returns the mastery report of a completed session.
    pub const REPORT: &str = "mastery-report";

    pub const SESSION: &str = "session";
    pub const STUDENT: &str = "student";
    pub const GRADE: &str = "grade";
    pub const TOPIC: &str = "topic";
    pub const ITEM: &str = "item";
    pub const ANSWER: &str = "answer";

    /// Response field an engine sets to `true` when the session is finished.
    pub const COMPLETE: &str = "complete";
}

/// Error returned by session operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    /// The caller supplied invalid input.
    InvalidInput(String),
    UnknownSession(String),
    Registry(RegistryError),
    /// The engine does not support a capability the protocol needs.
    Unsupported {
        engine: EngineId,
        capability: &'static str,
    },
    /// The engine rejected or could not complete the request.
    Engine(String),
    /// The engine returned something other than session data.
    UnexpectedResponse,
    /// The session has no mastery report yet.
    NotComplete,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::UnknownSession(id) => write!(f, "session `{id}` does not exist"),
            Self::Registry(error) => error.fmt(f),
            Self::Unsupported { engine, capability } => {
                write!(f, "engine `{engine}` does not support `{capability}`")
            }
            Self::Engine(reason) => f.write_str(reason),
            Self::UnexpectedResponse => write!(f, "the engine returned an unexpected response"),
            Self::NotComplete => write!(f, "the session is not complete yet"),
        }
    }
}

impl std::error::Error for SessionError {}

impl From<RegistryError> for SessionError {
    fn from(error: RegistryError) -> Self {
        Self::Registry(error)
    }
}

impl From<ContractError> for SessionError {
    fn from(error: ContractError) -> Self {
        Self::InvalidInput(error.to_string())
    }
}

/// The student taking part in a session. No account is required.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentProfile {
    name: String,
    grade: u8,
}

impl StudentProfile {
    pub const MAX_NAME_CHARS: usize = 40;

    /// Creates a profile. The name must be 1–40 characters and the grade 1–9
    /// (Swedish compulsory school).
    pub fn new(name: impl Into<String>, grade: u8) -> Result<Self, SessionError> {
        let name = name.into().trim().to_owned();
        if name.is_empty() || name.chars().count() > Self::MAX_NAME_CHARS {
            return Err(SessionError::InvalidInput(format!(
                "student name must be 1–{} characters",
                Self::MAX_NAME_CHARS
            )));
        }
        if !(1..=9).contains(&grade) {
            return Err(SessionError::InvalidInput(
                "grade must be between 1 and 9".into(),
            ));
        }
        Ok(Self { name, grade })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn grade(&self) -> u8 {
        self.grade
    }
}

/// A learning session as seen by the platform.
#[derive(Debug, Clone)]
pub struct Session {
    id: String,
    student: StudentProfile,
    engine: EngineId,
    topic: String,
    /// Seconds since the Unix epoch when the session was started.
    started_at: u64,
    report: Option<Value>,
}

impl Session {
    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn student(&self) -> &StudentProfile {
        &self.student
    }

    pub fn engine(&self) -> &EngineId {
        &self.engine
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// The engine's mastery report, stored unchanged once the session ends.
    pub fn report(&self) -> Option<&Value> {
        self.report.as_ref()
    }

    pub fn is_complete(&self) -> bool {
        self.report.is_some()
    }
}

/// Coordinates student sessions across registered engines.
pub struct LearningCoordinator {
    registry: EngineRegistry,
    sessions: BTreeMap<String, Session>,
    /// Makes session ids unique across server restarts.
    prefix: String,
    next_session: u64,
    next_request: u64,
}

impl LearningCoordinator {
    pub fn new(registry: EngineRegistry) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        Self {
            registry,
            sessions: BTreeMap::new(),
            prefix: format!("{:x}", nanos & 0xff_ffff),
            next_session: 1,
            next_request: 1,
        }
    }

    pub fn registry(&self) -> &EngineRegistry {
        &self.registry
    }

    /// Lists each engine that can run sessions, with the topics it offers.
    pub fn catalog(&mut self) -> Vec<(EngineIdentity, Value)> {
        let engines: Vec<EngineIdentity> = self
            .registry
            .identities()
            .filter(|identity| {
                self.registry.get(identity.id()).is_some_and(|engine| {
                    supports(engine.capabilities(), protocol::LIST_TOPICS)
                        && supports(engine.capabilities(), protocol::START)
                })
            })
            .cloned()
            .collect();

        engines
            .into_iter()
            .filter_map(|identity| {
                let topics = self
                    .call(identity.id(), protocol::LIST_TOPICS, None, Vec::new())
                    .ok()?;
                Some((identity, topics))
            })
            .collect()
    }

    /// Starts a session and returns its id and the engine's first activity.
    pub fn start(
        &mut self,
        student: StudentProfile,
        engine: &EngineId,
        topic: &str,
    ) -> Result<(String, Value), SessionError> {
        let topic = topic.trim();
        if topic.is_empty() {
            return Err(SessionError::InvalidInput("topic must not be empty".into()));
        }
        let id = format!("{}-{:04}", self.prefix, self.next_session);
        let activity = self.call(
            engine,
            protocol::START,
            Some(WorkflowStage::EducationalRequest),
            vec![
                (protocol::SESSION, id.clone()),
                (protocol::STUDENT, student.name.clone()),
                (protocol::GRADE, student.grade.to_string()),
                (protocol::TOPIC, topic.to_owned()),
            ],
        )?;
        self.next_session += 1;
        self.sessions.insert(
            id.clone(),
            Session {
                id: id.clone(),
                student,
                engine: engine.clone(),
                topic: topic.to_owned(),
                started_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs()),
                report: None,
            },
        );
        self.store_report_if_complete(&id, &activity)?;
        Ok((id, activity))
    }

    /// Returns the current activity of a session.
    pub fn current(&mut self, session: &str) -> Result<Value, SessionError> {
        self.session_call(session, protocol::CURRENT, Vec::new())
    }

    /// Moves a session past its current non-question activity.
    pub fn advance(&mut self, session: &str) -> Result<Value, SessionError> {
        self.session_call(session, protocol::ADVANCE, Vec::new())
    }

    /// Submits a student's answer to the current item.
    pub fn respond(
        &mut self,
        session: &str,
        item: &str,
        answer: &str,
    ) -> Result<Value, SessionError> {
        self.session_call(
            session,
            protocol::RESPOND,
            vec![
                (protocol::ITEM, item.to_owned()),
                (protocol::ANSWER, answer.to_owned()),
            ],
        )
    }

    /// Returns the stored mastery report of a completed session.
    pub fn report(&self, session: &str) -> Result<&Value, SessionError> {
        self.session(session)
            .ok_or_else(|| SessionError::UnknownSession(session.to_owned()))?
            .report()
            .ok_or(SessionError::NotComplete)
    }

    pub fn session(&self, id: &str) -> Option<&Session> {
        self.sessions.get(id)
    }

    /// Returns a student's sessions, oldest first.
    pub fn sessions_for<'a>(&'a self, student: &'a str) -> impl Iterator<Item = &'a Session> {
        self.sessions
            .values()
            .filter(move |session| session.student.name == student)
    }

    fn session_call(
        &mut self,
        session: &str,
        capability: &'static str,
        mut parameters: Vec<(&'static str, String)>,
    ) -> Result<Value, SessionError> {
        let engine = self
            .session(session)
            .ok_or_else(|| SessionError::UnknownSession(session.to_owned()))?
            .engine
            .clone();
        parameters.push((protocol::SESSION, session.to_owned()));
        let value = self.call(&engine, capability, None, parameters)?;
        self.store_report_if_complete(session, &value)?;
        Ok(value)
    }

    /// Once the engine marks a session complete, fetch and store its report.
    fn store_report_if_complete(
        &mut self,
        session: &str,
        value: &Value,
    ) -> Result<(), SessionError> {
        let complete = value.get(protocol::COMPLETE).and_then(Value::as_bool) == Some(true);
        let Some(stored) = self.sessions.get(session) else {
            return Ok(());
        };
        if !complete || stored.report.is_some() {
            return Ok(());
        }
        let engine = stored.engine.clone();
        let report = self.call(
            &engine,
            protocol::REPORT,
            Some(WorkflowStage::MasteryEvaluation),
            vec![(protocol::SESSION, session.to_owned())],
        )?;
        if let Some(stored) = self.sessions.get_mut(session) {
            stored.report = Some(report);
        }
        Ok(())
    }

    fn call(
        &mut self,
        engine: &EngineId,
        capability: &'static str,
        stage: Option<WorkflowStage>,
        parameters: Vec<(&'static str, String)>,
    ) -> Result<Value, SessionError> {
        let request_id = RequestId::new(format!("{}-r{}", self.prefix, self.next_request))?;
        self.next_request += 1;
        let mut request =
            EngineRequest::new(request_id, engine.clone(), Capability::new(capability)?);
        if let Some(stage) = stage {
            request = request.with_stage(stage);
        }
        for (key, value) in parameters {
            request = request.with_parameter(key, value)?;
        }

        let response = self.registry.route(&request)?;
        match response.status() {
            ResponseStatus::Completed(ResponseBody::Data(value)) => Ok(value.clone()),
            ResponseStatus::Completed(_) => Err(SessionError::UnexpectedResponse),
            ResponseStatus::Unsupported => Err(SessionError::Unsupported {
                engine: engine.clone(),
                capability,
            }),
            ResponseStatus::Failed(reason) => Err(SessionError::Engine(reason.clone())),
        }
    }
}

fn supports(capabilities: &crate::contracts::EngineCapabilities, name: &str) -> bool {
    Capability::new(name).is_ok_and(|capability| capabilities.supports(&capability))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::contracts::{Engine, EngineCapabilities, EngineResponse, Version};

    /// Test engine that completes a session after a fixed number of answers.
    struct CountingEngine {
        identity: EngineIdentity,
        capabilities: EngineCapabilities,
        answers: Mutex<BTreeMap<String, u32>>,
    }

    impl CountingEngine {
        fn new() -> Self {
            Self {
                identity: EngineIdentity::new(
                    EngineId::new("counting").unwrap(),
                    "Counting",
                    Version::new(0, 1, 0),
                    "Test",
                )
                .unwrap(),
                capabilities: EngineCapabilities::new(
                    [
                        protocol::LIST_TOPICS,
                        protocol::START,
                        protocol::CURRENT,
                        protocol::RESPOND,
                        protocol::REPORT,
                    ]
                    .map(|c| Capability::new(c).unwrap()),
                ),
                answers: Mutex::default(),
            }
        }
    }

    impl Engine for CountingEngine {
        fn identity(&self) -> &EngineIdentity {
            &self.identity
        }

        fn capabilities(&self) -> &EngineCapabilities {
            &self.capabilities
        }

        fn handle(&self, request: &EngineRequest) -> EngineResponse {
            let session = request.parameters().get(protocol::SESSION).cloned();
            let mut answers = self.answers.lock().unwrap();
            let data = match request.capability().as_str() {
                protocol::LIST_TOPICS => Value::object([("topics", Value::from(vec!["t".into()]))]),
                protocol::START => {
                    if request.parameters()[protocol::TOPIC] != "t" {
                        return EngineResponse::failed(request, "unknown topic").unwrap();
                    }
                    answers.insert(session.unwrap(), 0);
                    Value::object([("count", Value::from(0u32))])
                }
                protocol::RESPOND => {
                    let count = answers.get_mut(&session.unwrap()).unwrap();
                    *count += 1;
                    Value::object([
                        ("count", Value::from(*count)),
                        (protocol::COMPLETE, Value::from(*count >= 2)),
                    ])
                }
                protocol::REPORT => {
                    Value::object([("answers", Value::from(answers[&session.unwrap()]))])
                }
                _ => Value::Null,
            };
            EngineResponse::completed(request, ResponseBody::Data(data))
        }
    }

    fn coordinator() -> LearningCoordinator {
        let mut registry = EngineRegistry::new();
        registry.register(CountingEngine::new()).unwrap();
        LearningCoordinator::new(registry)
    }

    fn counting() -> EngineId {
        EngineId::new("counting").unwrap()
    }

    #[test]
    fn validates_student_profiles() {
        assert!(StudentProfile::new("Sara", 6).is_ok());
        assert!(StudentProfile::new("  ", 6).is_err());
        assert!(StudentProfile::new("x".repeat(41), 6).is_err());
        assert!(StudentProfile::new("Sara", 0).is_err());
        assert!(StudentProfile::new("Sara", 10).is_err());
    }

    #[test]
    fn lists_engines_that_can_run_sessions() {
        let mut coordinator = coordinator();
        let catalog = coordinator.catalog();
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog[0].0.id(), &counting());
    }

    #[test]
    fn session_progresses_and_stores_the_engine_report_unchanged() {
        let mut coordinator = coordinator();
        let student = StudentProfile::new("Sara", 6).unwrap();
        let (id, first) = coordinator.start(student, &counting(), "t").unwrap();
        assert_eq!(first.get("count").and_then(Value::as_int), Some(0));
        assert_eq!(coordinator.report(&id), Err(SessionError::NotComplete));

        coordinator.respond(&id, "q1", "a").unwrap();
        assert!(!coordinator.session(&id).unwrap().is_complete());
        coordinator.respond(&id, "q2", "a").unwrap();

        let report = coordinator.report(&id).unwrap();
        assert_eq!(report.get("answers").and_then(Value::as_int), Some(2));
        assert_eq!(coordinator.sessions_for("Sara").count(), 1);
        assert_eq!(coordinator.sessions_for("Omar").count(), 0);
    }

    #[test]
    fn reports_errors_for_invalid_requests() {
        let mut coordinator = coordinator();
        let student = StudentProfile::new("Sara", 6).unwrap();

        assert_eq!(
            coordinator.start(student.clone(), &counting(), "other"),
            Err(SessionError::Engine("unknown topic".into()))
        );
        assert!(matches!(
            coordinator.start(student.clone(), &EngineId::new("language").unwrap(), "t"),
            Err(SessionError::Registry(RegistryError::UnknownEngine(_)))
        ));
        assert!(matches!(
            coordinator.current("missing"),
            Err(SessionError::UnknownSession(_))
        ));

        let (id, _) = coordinator.start(student, &counting(), "t").unwrap();
        assert!(matches!(
            coordinator.advance(&id),
            Err(SessionError::Unsupported { .. })
        ));
    }
}
