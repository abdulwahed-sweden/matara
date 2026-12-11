//! MÄTARA Mathematics Engine.
//!
//! A specialized engine that owns its mathematical knowledge model, teaching
//! sequence, item generation, answer interpretation, misconception
//! diagnosis, adaptation, and mastery evaluation. It currently teaches one
//! topic: equivalent fractions (likvärdiga bråk), grade 6.
//!
//! All behavior is local and rule-based. No AI model is involved.

mod fraction;
mod items;
mod learner;
mod text;
mod topic;

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, MutexGuard};

use matara_core::contracts::{
    Capability, Engine, EngineCapabilities, EngineId, EngineIdentity, EngineRequest,
    EngineResponse, ResponseBody, Version,
};
use matara_core::session::protocol;
use matara_core::value::Value;

use crate::learner::Learner;

pub const ENGINE_ID: &str = "mathematics";

/// The Mathematics Engine. Holds one learner model per session.
pub struct MathematicsEngine {
    identity: EngineIdentity,
    capabilities: EngineCapabilities,
    learners: Mutex<HashMap<String, Learner>>,
}

impl Default for MathematicsEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl MathematicsEngine {
    pub fn new() -> Self {
        let identity = EngineIdentity::new(
            EngineId::new(ENGINE_ID).expect("valid engine id"),
            "Mathematics Engine",
            Version::new(0, 1, 0),
            "Mathematics",
        )
        .expect("valid identity");
        let capabilities = EngineCapabilities::new(
            [
                protocol::LIST_TOPICS,
                protocol::START,
                protocol::CURRENT,
                protocol::ADVANCE,
                protocol::RESPOND,
                protocol::REPORT,
            ]
            .map(|c| Capability::new(c).expect("valid capability")),
        );
        Self {
            identity,
            capabilities,
            learners: Mutex::default(),
        }
    }

    fn learners(&self) -> MutexGuard<'_, HashMap<String, Learner>> {
        // A panic while holding the lock cannot leave a learner half-updated
        // in a way that matters more than losing the session, so recover.
        self.learners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn dispatch(&self, request: &EngineRequest) -> Result<Value, String> {
        let param = |name: &str| {
            request
                .parameters()
                .get(name)
                .map(String::as_str)
                .ok_or_else(|| format!("missing parameter `{name}`"))
        };
        match request.capability().as_str() {
            protocol::LIST_TOPICS => Ok(topics()),
            protocol::START => {
                let session = param(protocol::SESSION)?;
                let topic_id = param(protocol::TOPIC)?;
                if topic_id != topic::TOPIC_ID {
                    return Err(format!("the Mathematics Engine has no topic `{topic_id}`"));
                }
                let grade = param(protocol::GRADE)?
                    .parse::<u8>()
                    .map_err(|_| "grade must be a number".to_owned())?;
                let mut learners = self.learners();
                if learners.contains_key(session) {
                    return Err(format!("session `{session}` already exists"));
                }
                let learner = Learner::new(
                    session.to_owned(),
                    param(protocol::STUDENT)?.to_owned(),
                    grade,
                    seed(session),
                );
                let value = learner.current();
                learners.insert(session.to_owned(), learner);
                Ok(value)
            }
            protocol::CURRENT => self.with_learner(param(protocol::SESSION)?, |l| Ok(l.current())),
            protocol::ADVANCE => self.with_learner(param(protocol::SESSION)?, Learner::advance),
            protocol::RESPOND => {
                let item = param(protocol::ITEM)?;
                let answer = param(protocol::ANSWER)?;
                self.with_learner(param(protocol::SESSION)?, |l| l.respond(item, answer))
            }
            protocol::REPORT => self.with_learner(param(protocol::SESSION)?, |l| l.report()),
            other => Err(format!("unsupported capability `{other}`")),
        }
    }

    fn with_learner(
        &self,
        session: &str,
        action: impl FnOnce(&mut Learner) -> Result<Value, String>,
    ) -> Result<Value, String> {
        let mut learners = self.learners();
        let learner = learners
            .get_mut(session)
            .ok_or_else(|| format!("the Mathematics Engine has no session `{session}`"))?;
        action(learner)
    }
}

impl Engine for MathematicsEngine {
    fn identity(&self) -> &EngineIdentity {
        &self.identity
    }

    fn capabilities(&self) -> &EngineCapabilities {
        &self.capabilities
    }

    fn handle(&self, request: &EngineRequest) -> EngineResponse {
        if !self.capabilities.supports(request.capability()) {
            return EngineResponse::unsupported(request);
        }
        match self.dispatch(request) {
            Ok(value) => EngineResponse::completed(request, ResponseBody::Data(value)),
            Err(reason) => {
                EngineResponse::failed(request, reason).expect("failure reasons are non-empty")
            }
        }
    }
}

fn topics() -> Value {
    Value::object([(
        "topics",
        Value::List(vec![Value::object([
            ("id", Value::from(topic::TOPIC_ID)),
            ("title", topic::title().value()),
            ("grade", Value::from(topic::TARGET_GRADE)),
            ("curriculum", topic::curriculum()),
            (
                "objectives",
                Value::List(topic::Objective::ALL.iter().map(|o| o.value()).collect()),
            ),
        ])]),
    )])
}

/// Per-session seed, so practice items vary between sessions.
fn seed(session: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    session.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use matara_core::contracts::{MasteryStatus, RequestId, ResponseStatus};
    use matara_core::registry::EngineRegistry;
    use matara_core::session::{LearningCoordinator, SessionError, StudentProfile};

    use super::*;
    use crate::items::{Format, Item, correct_answer};
    use crate::learner::{MAX_PRACTICE_ITEMS, Phase};
    use crate::topic::{Misconception, Objective};

    /// Registers a shared engine so tests can inspect its learner models
    /// while all requests still go through the registry and coordinator.
    struct Shared(Arc<MathematicsEngine>);

    impl Engine for Shared {
        fn identity(&self) -> &EngineIdentity {
            self.0.identity()
        }

        fn capabilities(&self) -> &EngineCapabilities {
            self.0.capabilities()
        }

        fn handle(&self, request: &EngineRequest) -> EngineResponse {
            self.0.handle(request)
        }
    }

    struct Harness {
        engine: Arc<MathematicsEngine>,
        coordinator: LearningCoordinator,
    }

    impl Harness {
        fn new() -> Self {
            let engine = Arc::new(MathematicsEngine::new());
            let mut registry = EngineRegistry::new();
            registry.register(Shared(Arc::clone(&engine))).unwrap();
            Self {
                engine,
                coordinator: LearningCoordinator::new(registry),
            }
        }

        fn start(&mut self) -> String {
            let student = StudentProfile::new("Sara", 6).unwrap();
            self.coordinator
                .start(student, &math(), topic::TOPIC_ID)
                .unwrap()
                .0
        }

        /// The open item, read from the engine's learner model. Students
        /// never receive this; only tests use it to answer deliberately.
        fn open_item(&self, session: &str) -> (Item, Phase) {
            let learners = self.engine.learners();
            let learner = &learners[session];
            (learner.open_item().unwrap().clone(), learner.phase())
        }

        /// Drives a session to completion, answering each item with
        /// `answer`. Returns every screen and the final report.
        fn run(&mut self, answer: impl Fn(&Item, Phase) -> String) -> (Vec<Value>, Value) {
            let id = self.start();
            let mut screens = Vec::new();
            let mut screen = self.coordinator.current(&id).unwrap();
            for _ in 0..500 {
                screens.push(screen.clone());
                if screen.get(protocol::COMPLETE).and_then(Value::as_bool) == Some(true) {
                    let report = self.coordinator.report(&id).unwrap().clone();
                    return (screens, report);
                }
                screen = if kind(&screen) == "question" {
                    let (item, phase) = self.open_item(&id);
                    self.coordinator
                        .respond(&id, &item.id, &answer(&item, phase))
                        .unwrap()
                } else {
                    self.coordinator.advance(&id).unwrap()
                };
            }
            panic!("session did not complete");
        }
    }

    fn math() -> EngineId {
        EngineId::new(ENGINE_ID).unwrap()
    }

    fn kind(value: &Value) -> &str {
        value.get("kind").and_then(Value::as_str).unwrap_or("")
    }

    fn item_id(value: &Value) -> String {
        value
            .get("item")
            .and_then(|i| i.get("id"))
            .and_then(Value::as_str)
            .unwrap()
            .to_owned()
    }

    fn feedback(value: &Value) -> &Value {
        value.get("feedback").unwrap()
    }

    fn statuses(report: &Value) -> Vec<(String, String)> {
        report
            .get("objectives")
            .and_then(Value::as_list)
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row.get("objective")
                        .and_then(|o| o.get("id"))
                        .and_then(Value::as_str)
                        .unwrap()
                        .to_owned(),
                    row.get("status")
                        .and_then(|s| s.get("id"))
                        .and_then(Value::as_str)
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect()
    }

    /// A wrong answer that reveals the additive misconception when the item
    /// allows it, and is plainly wrong otherwise.
    fn additive_answer(item: &Item) -> String {
        match &item.format {
            Format::Number { base, known, .. } => match known {
                items::Known::Denominator(d) => (base.n + (d - base.d)).max(0).to_string(),
                items::Known::Numerator(n) => (base.d + (n - base.n)).max(1).to_string(),
            },
            Format::Fraction(rule) => format!("{}/{}", rule.base.n + 1, rule.base.d + 1),
            Format::Choice(options) | Format::Multi(options) => {
                let index = options
                    .iter()
                    .position(|o| o.tag == Some(Misconception::Additive))
                    .or_else(|| options.iter().position(|o| !o.correct))
                    .unwrap();
                char::from(b'a' + u8::try_from(index).unwrap()).to_string()
            }
        }
    }

    #[test]
    fn identity_and_capabilities() {
        let engine = MathematicsEngine::new();
        assert_eq!(engine.identity().id().as_str(), "mathematics");
        assert_eq!(engine.identity().domain(), "Mathematics");
        assert_eq!(engine.capabilities().len(), 6);
        for capability in [protocol::START, protocol::RESPOND, protocol::REPORT] {
            assert!(
                engine
                    .capabilities()
                    .supports(&Capability::new(capability).unwrap())
            );
        }
    }

    #[test]
    fn rejects_unsupported_capabilities_and_bad_requests() {
        let engine = MathematicsEngine::new();
        let request = |capability: &str| {
            EngineRequest::new(
                RequestId::new("r").unwrap(),
                math(),
                Capability::new(capability).unwrap(),
            )
        };

        let response = engine.handle(&request("translate-text"));
        assert_eq!(response.status(), &ResponseStatus::Unsupported);

        let response = engine.handle(&request(protocol::CURRENT));
        assert!(matches!(response.status(), ResponseStatus::Failed(r) if r.contains("session")));

        let unknown_topic = request(protocol::START)
            .with_parameter(protocol::SESSION, "s")
            .unwrap()
            .with_parameter(protocol::TOPIC, "algebra")
            .unwrap();
        assert!(matches!(
            engine.handle(&unknown_topic).status(),
            ResponseStatus::Failed(r) if r.contains("algebra")
        ));
    }

    #[test]
    fn routes_through_the_registry_and_lists_the_topic() {
        let mut harness = Harness::new();
        let catalog = harness.coordinator.catalog();
        assert_eq!(catalog.len(), 1);
        let topics = catalog[0].1.get("topics").and_then(Value::as_list).unwrap();
        assert_eq!(
            topics[0].get("id").and_then(Value::as_str),
            Some(topic::TOPIC_ID)
        );
        assert_eq!(
            topics[0]
                .get("objectives")
                .and_then(Value::as_list)
                .map(<[_]>::len),
            Some(5)
        );
    }

    #[test]
    fn invalid_answers_and_out_of_order_requests_are_handled() {
        let mut harness = Harness::new();
        let id = harness.start();
        let c = &mut harness.coordinator;

        assert!(matches!(
            c.respond(&id, "D1", "a"),
            Err(SessionError::Engine(_))
        ));
        let screen = c.advance(&id).unwrap();
        assert_eq!(item_id(&screen), "D1");

        assert!(c.respond(&id, "D2", "a").is_err());
        let screen = c.respond(&id, "D1", "zz").unwrap();
        assert_eq!(
            feedback(&screen).get("invalid").and_then(Value::as_bool),
            Some(true)
        );
        assert_eq!(item_id(&screen), "D1");
        assert!(c.advance(&id).is_err());
        assert!(c.report(&id).is_err());
    }

    #[test]
    fn initial_assessment_identifies_strengths_misconceptions_and_focus() {
        let mut harness = Harness::new();
        let id = harness.start();
        harness.coordinator.advance(&id).unwrap();
        // Strong on meaning and visual items, additive errors elsewhere.
        let mut screen = Value::Null;
        for _ in 0..10 {
            let (item, _) = harness.open_item(&id);
            let answer = match item.objective {
                Objective::Meaning | Objective::Visual => correct_answer(&item),
                _ => additive_answer(&item),
            };
            screen = harness.coordinator.respond(&id, &item.id, &answer).unwrap();
            assert_eq!(
                feedback(&screen).get("recorded").and_then(Value::as_bool),
                Some(true)
            );
        }
        assert_eq!(kind(&screen), "summary");
        let found: Vec<&str> = screen
            .get("misconceptions")
            .and_then(Value::as_list)
            .unwrap()
            .iter()
            .filter_map(|m| m.get("id").and_then(Value::as_str))
            .collect();
        assert!(found.contains(&"additive"), "{found:?}");

        let lesson = harness.coordinator.advance(&id).unwrap();
        assert_eq!(kind(&lesson), "lesson");
        let sections = lesson
            .get("lesson")
            .and_then(|l| l.get("sections"))
            .and_then(Value::as_list)
            .unwrap();
        let focus: Vec<bool> = sections
            .iter()
            .map(|s| s.get("focus").and_then(Value::as_bool).unwrap())
            .collect();
        // meaning, visual mastered; expand, simplify, missing in focus.
        assert_eq!(focus, [false, false, true, true, true]);

        // Practice starts by targeting the additive misconception.
        let practice = harness.coordinator.advance(&id).unwrap();
        let (item, phase) = harness.open_item(&id);
        assert_eq!(phase, Phase::Practice);
        assert_eq!(item.objective, Objective::Missing, "{practice:?}");
        assert!(item.exposes().contains(&Misconception::Additive));
    }

    #[test]
    fn practice_gives_feedback_hints_retries_and_targeted_explanations() {
        let mut harness = Harness::new();
        let id = harness.start();
        let c = &mut harness.coordinator;
        c.advance(&id).unwrap();
        for _ in 0..10 {
            let (item, _) = harness.open_item(&id);
            harness
                .coordinator
                .respond(&id, &item.id, &additive_answer(&item))
                .unwrap();
        }
        harness.coordinator.advance(&id).unwrap(); // summary -> lesson
        harness.coordinator.advance(&id).unwrap(); // lesson -> practice

        // First wrong attempt: explanation, misconception, hint, retry.
        let (item, _) = harness.open_item(&id);
        let first_item = item.id.clone();
        let screen = harness
            .coordinator
            .respond(&id, &item.id, &additive_answer(&item))
            .unwrap();
        let fb = feedback(&screen);
        assert_eq!(fb.get("correct").and_then(Value::as_bool), Some(false));
        assert_eq!(fb.get("retry").and_then(Value::as_bool), Some(true));
        assert!(fb.get("hint").and_then(|h| h.get("sv")).is_some());
        assert_eq!(
            fb.get("misconception")
                .and_then(|m| m.get("id"))
                .and_then(Value::as_str),
            Some("additive")
        );
        assert!(
            fb.get("solution").is_none(),
            "answer must not be given away"
        );
        assert_eq!(item_id(&screen), first_item);
        assert_eq!(harness.coordinator.current(&id).unwrap(), screen);
        let invalid = harness.coordinator.respond(&id, &item.id, "").unwrap();
        assert_eq!(
            feedback(&invalid).get("invalid").and_then(Value::as_bool),
            Some(true)
        );
        assert_eq!(harness.coordinator.current(&id).unwrap(), screen);
        // Additive seen before in the initial assessment: a targeted
        // explanation is queued after this item.
        let screen = harness
            .coordinator
            .respond(&id, &item.id, &correct_answer(&item))
            .unwrap();
        assert_eq!(
            feedback(&screen).get("correct").and_then(Value::as_bool),
            Some(true)
        );
        assert_eq!(kind(&screen), "explanation");
        assert!(
            harness
                .coordinator
                .current(&id)
                .unwrap()
                .get("feedback")
                .is_none()
        );
        assert_eq!(
            screen
                .get("misconception")
                .and_then(|m| m.get("id"))
                .and_then(Value::as_str),
            Some("additive")
        );

        // Three wrong attempts reveal the solution and move on.
        harness.coordinator.advance(&id).unwrap();
        let (item, _) = harness.open_item(&id);
        let mut screen = Value::Null;
        for _ in 0..3 {
            screen = harness
                .coordinator
                .respond(&id, &item.id, &additive_answer(&item))
                .unwrap();
        }
        let fb = feedback(&screen);
        assert_eq!(fb.get("retry").and_then(Value::as_bool), Some(false));
        assert!(fb.get("solution").is_some());
    }

    #[test]
    fn strong_student_gets_challenge_items_and_masters_the_topic() {
        let mut harness = Harness::new();
        let (screens, report) = harness.run(|item, _| correct_answer(item));

        let practice_levels: Vec<i64> = screens
            .iter()
            .filter(|s| s.get("phase").and_then(Value::as_str) == Some("practice"))
            .filter_map(|s| {
                s.get("item")
                    .and_then(|i| i.get("level"))
                    .and_then(Value::as_int)
            })
            .collect();
        assert_eq!(practice_levels.len(), 5, "one challenge per objective");
        assert!(practice_levels.iter().all(|l| *l == 3));

        assert!(statuses(&report).iter().all(|(_, s)| s == "mastered"));
        assert_eq!(
            report
                .get("overall")
                .and_then(|o| o.get("id"))
                .and_then(Value::as_str),
            Some("mastered")
        );
        let results = report
            .get("mastery_results")
            .and_then(Value::as_list)
            .unwrap();
        for result in results {
            let evidence = result.get("evidence").and_then(Value::as_list).unwrap();
            assert!(
                evidence.len() >= 2,
                "mastery rests on several pieces of evidence"
            );
        }
    }

    #[test]
    fn complete_journey_shows_learning_progress_and_honest_mastery() {
        // A student who starts with the additive misconception everywhere,
        // learns during practice (after one mistake per item), and then
        // does well on the final assessment except for simplification.
        let mut harness = Harness::new();
        let mistakes = std::cell::RefCell::new(std::collections::HashSet::new());
        let (screens, report) = harness.run(|item, phase| match phase {
            Phase::Initial => additive_answer(item),
            Phase::Practice => {
                if mistakes.borrow_mut().insert(item.id.clone()) {
                    additive_answer(item)
                } else {
                    correct_answer(item)
                }
            }
            _ if item.objective == Objective::Simplify && item.id == "F4" => "9/12".into(),
            _ => correct_answer(item),
        });

        let kinds: Vec<&str> = screens.iter().map(kind).collect();
        for expected in [
            "info",
            "question",
            "summary",
            "lesson",
            "explanation",
            "complete",
        ] {
            assert!(kinds.contains(&expected), "missing {expected} screen");
        }
        let practice_items = report
            .get("practice")
            .and_then(|p| p.get("items"))
            .and_then(Value::as_int)
            .unwrap();
        assert!(
            practice_items >= 10,
            "weak start needs more practice: {practice_items}"
        );
        assert!(practice_items <= MAX_PRACTICE_ITEMS as i64);

        let initial = report
            .get("initial")
            .and_then(|s| s.get("correct"))
            .and_then(Value::as_int);
        let fin = report
            .get("final")
            .and_then(|s| s.get("correct"))
            .and_then(Value::as_int);
        assert!(fin > initial, "progress from {initial:?} to {fin:?}");

        let statuses = statuses(&report);
        assert!(
            statuses.contains(&("simplify".into(), "developing".into())),
            "{statuses:?}"
        );
        assert!(statuses.contains(&("meaning".into(), "mastered".into())));
        assert_eq!(
            report
                .get("overall")
                .and_then(|o| o.get("id"))
                .and_then(Value::as_str),
            Some("developing")
        );

        let misconceptions = report
            .get("misconceptions")
            .and_then(Value::as_list)
            .unwrap();
        let status_of = |id: &str| {
            misconceptions
                .iter()
                .find(|m| {
                    m.get("misconception")
                        .and_then(|x| x.get("id"))
                        .and_then(Value::as_str)
                        == Some(id)
                })
                .and_then(|m| m.get("status"))
                .and_then(Value::as_str)
        };
        assert_eq!(status_of("additive"), Some("not-seen-in-final"));
        assert_eq!(status_of("incomplete-simplification"), Some("persists"));

        let next = report
            .get("next_step")
            .and_then(|n| n.get("sv"))
            .and_then(Value::as_str)
            .unwrap();
        assert!(next.contains("Förkorta"), "{next}");

        // Evidence: each objective row lists its initial and final answers.
        let row = &report.get("objectives").and_then(Value::as_list).unwrap()[3];
        assert_eq!(
            row.get("evidence").and_then(Value::as_list).map(<[_]>::len),
            Some(4)
        );
    }

    #[test]
    fn struggling_student_is_capped_and_reported_as_not_mastered() {
        let mut harness = Harness::new();
        let (_, report) = harness.run(|item, _| additive_answer(item));
        let practice = report.get("practice").unwrap();
        assert_eq!(practice.get("capped").and_then(Value::as_bool), Some(true));
        assert_eq!(
            practice.get("items").and_then(Value::as_int),
            Some(MAX_PRACTICE_ITEMS as i64)
        );
        assert!(statuses(&report).iter().all(|(_, s)| s == "not-mastered"));
        // Misconception targeting must not crowd out any objective.
        for row in report.get("objectives").and_then(Value::as_list).unwrap() {
            let practiced = row
                .get("practice")
                .and_then(|p| p.get("total"))
                .and_then(Value::as_int)
                .unwrap();
            assert!(practiced >= 2, "objective practiced only {practiced} times");
        }
        assert_eq!(
            report
                .get("overall")
                .and_then(|o| o.get("id"))
                .and_then(Value::as_str),
            Some("not-mastered")
        );
    }

    #[test]
    fn practice_covers_every_objective_when_starting_levels_differ() {
        // Meaning and visual start higher (correct in the initial
        // assessment); the rest start at level 1. Practice answers are all
        // wrong, so no objective is ever finished.
        let mut harness = Harness::new();
        let (_, report) = harness.run(|item, phase| match phase {
            Phase::Initial if matches!(item.objective, Objective::Meaning | Objective::Visual) => {
                correct_answer(item)
            }
            _ => additive_answer(item),
        });
        for row in report.get("objectives").and_then(Value::as_list).unwrap() {
            let practiced = row
                .get("practice")
                .and_then(|p| p.get("total"))
                .and_then(Value::as_int)
                .unwrap();
            assert!(practiced >= 3, "objective practiced only {practiced} times");
        }
    }

    #[test]
    fn scores_separate_completion_from_correctness() {
        let mut harness = Harness::new();
        let id = harness.start();
        harness.coordinator.advance(&id).unwrap();
        let mut screen = Value::Null;
        for i in 0..10 {
            let (item, _) = harness.open_item(&id);
            let answer = if i < 2 {
                correct_answer(&item)
            } else {
                additive_answer(&item)
            };
            screen = harness.coordinator.respond(&id, &item.id, &answer).unwrap();
            let initial = screen.get("scores").and_then(|s| s.get("initial")).unwrap();
            assert_eq!(initial.get("answered").and_then(Value::as_int), Some(i + 1));
            if i < 9 {
                // No running score while the assessment is in progress.
                assert_eq!(initial.get("correct"), Some(&Value::Null));
            }
        }
        let initial = screen.get("scores").and_then(|s| s.get("initial")).unwrap();
        assert_eq!(initial.get("correct").and_then(Value::as_int), Some(2));
        assert_eq!(initial.get("total").and_then(Value::as_int), Some(10));
    }

    #[test]
    fn every_mastery_status_has_distinct_labels_in_both_languages() {
        use crate::learner::status_value;
        let statuses = [
            MasteryStatus::Mastered,
            MasteryStatus::Developing,
            MasteryStatus::NotMastered,
            MasteryStatus::InsufficientEvidence,
        ];
        let labels: Vec<(String, String)> = statuses
            .iter()
            .map(|s| {
                let v = status_value(*s);
                assert_eq!(v.get("id").and_then(Value::as_str), Some(s.as_str()));
                let label = |lang| {
                    v.get("label")
                        .and_then(|l| l.get(lang))
                        .and_then(Value::as_str)
                        .unwrap()
                        .to_owned()
                };
                (label("sv"), label("ar"))
            })
            .collect();
        for (i, a) in labels.iter().enumerate() {
            assert!(!a.0.is_empty() && !a.1.is_empty());
            for b in &labels[i + 1..] {
                assert!(
                    a.0 != b.0 && a.1 != b.1,
                    "labels must not collide: {a:?} {b:?}"
                );
            }
        }
    }

    #[test]
    fn mastery_needs_more_than_one_correct_answer() {
        use crate::learner::mastery_status;
        assert_eq!(mastery_status(2, 2), MasteryStatus::Mastered);
        assert_eq!(mastery_status(1, 2), MasteryStatus::Developing);
        assert_eq!(mastery_status(0, 2), MasteryStatus::NotMastered);
        assert_eq!(mastery_status(1, 1), MasteryStatus::InsufficientEvidence);
    }
}
