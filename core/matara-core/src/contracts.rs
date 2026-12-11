//! Shared engine contracts.
//!
//! These types define what specialized engines and the platform exchange.
//! They carry no educational logic: each engine decides how to interpret a
//! request, how to assess a response, and when mastery has been reached.
//! The contracts only enforce structural validity, such as well-formed
//! identifiers, request/response correlation, and evidence behind mastery
//! claims.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::value::Value;

/// Error returned when a contract value is structurally invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractError {
    /// A required text field was empty or contained only whitespace.
    EmptyField(&'static str),
    /// An identifier did not match `[a-z][a-z0-9_-]*`.
    InvalidIdentifier { field: &'static str, value: String },
    /// A mastery result was reported as mastered without supporting evidence.
    MasteryWithoutEvidence,
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "{field} must not be empty"),
            Self::InvalidIdentifier { field, value } => write!(
                f,
                "{field} `{value}` must start with a lowercase ASCII letter and contain only \
                 lowercase ASCII letters, digits, `-` or `_`"
            ),
            Self::MasteryWithoutEvidence => {
                write!(f, "a mastered result must reference supporting evidence")
            }
        }
    }
}

impl std::error::Error for ContractError {}

/// Validates free text: trims it and rejects empty values.
fn required_text(field: &'static str, value: impl Into<String>) -> Result<String, ContractError> {
    let value = value.into();
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ContractError::EmptyField(field));
    }
    Ok(trimmed.to_owned())
}

/// Validates a machine identifier: `[a-z][a-z0-9_-]*`.
fn identifier(field: &'static str, value: impl Into<String>) -> Result<String, ContractError> {
    let value = value.into();
    if value.is_empty() {
        return Err(ContractError::EmptyField(field));
    }
    let mut chars = value.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if valid {
        Ok(value)
    } else {
        Err(ContractError::InvalidIdentifier { field, value })
    }
}

/// Defines a validated string newtype.
macro_rules! string_newtype {
    ($(#[$meta:meta])* $name:ident, $field:literal, $validate:path) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Creates a validated value.
            pub fn new(value: impl Into<String>) -> Result<Self, ContractError> {
                $validate($field, value).map(Self)
            }

            /// Returns the value as a string slice.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_newtype!(
    /// Unique engine identifier, e.g. `mathematics`.
    EngineId,
    "engine id",
    identifier
);

string_newtype!(
    /// An operation an engine supports, e.g. `evaluate-response`.
    ///
    /// Capabilities are open-ended identifiers rather than a fixed list, so each
    /// engine declares the operations that make sense for its domain.
    Capability,
    "capability",
    identifier
);

string_newtype!(
    /// Caller-assigned identifier used to correlate a response with its request.
    RequestId,
    "request id",
    required_text
);

string_newtype!(
    /// Opaque reference to a learning objective in an external curriculum source.
    ///
    /// The core does not interpret the reference, so no curriculum, standard or
    /// textbook is built into the contracts.
    ObjectiveRef,
    "objective reference",
    required_text
);

string_newtype!(
    /// Opaque reference to evidence: a student response, submitted work, an
    /// observation, or a source.
    EvidenceRef,
    "evidence reference",
    required_text
);

/// Engine version, following `major.minor.patch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Creates a version.
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

// --- A. Engine Identity -----------------------------------------------------

/// Identifies an engine, its version, and its educational domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineIdentity {
    id: EngineId,
    name: String,
    version: Version,
    domain: String,
}

impl EngineIdentity {
    /// Creates an identity. `name` and `domain` must not be empty.
    ///
    /// The domain is free text, so new educational domains need no core change.
    pub fn new(
        id: EngineId,
        name: impl Into<String>,
        version: Version,
        domain: impl Into<String>,
    ) -> Result<Self, ContractError> {
        Ok(Self {
            id,
            name: required_text("engine name", name)?,
            version,
            domain: required_text("engine domain", domain)?,
        })
    }

    pub fn id(&self) -> &EngineId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn version(&self) -> Version {
        self.version
    }

    pub fn domain(&self) -> &str {
        &self.domain
    }
}

// --- B. Engine Capabilities -------------------------------------------------

/// The set of capabilities an engine declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineCapabilities(BTreeSet<Capability>);

impl EngineCapabilities {
    /// Creates a capability set. Duplicates are merged.
    pub fn new(capabilities: impl IntoIterator<Item = Capability>) -> Self {
        Self(capabilities.into_iter().collect())
    }

    /// Returns whether the engine declares `capability`.
    pub fn supports(&self, capability: &Capability) -> bool {
        self.0.contains(capability)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Capability> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

// --- Shared workflow --------------------------------------------------------

/// Stages of the shared general workflow.
///
/// A stage gives a request coordination context only. Engines may combine,
/// repeat, or skip stages and add their own internal steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkflowStage {
    EducationalRequest,
    CurriculumAndSourceAnalysis,
    DomainKnowledgeInterpretation,
    LearningStrategySelection,
    LearningExperienceGeneration,
    PracticeAndFeedback,
    Assessment,
    MasteryEvaluation,
    LearningGapIdentification,
    StudentLearningRecordUpdate,
}

// --- C. Request and Response ------------------------------------------------

/// Engine-defined key/value data carried by requests and responses.
pub type Parameters = BTreeMap<String, String>;

/// A task sent from the platform to one engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineRequest {
    id: RequestId,
    engine: EngineId,
    capability: Capability,
    stage: Option<WorkflowStage>,
    objectives: Vec<ObjectiveRef>,
    parameters: Parameters,
}

impl EngineRequest {
    /// Creates a request asking `engine` to perform `capability`.
    pub fn new(id: RequestId, engine: EngineId, capability: Capability) -> Self {
        Self {
            id,
            engine,
            capability,
            stage: None,
            objectives: Vec::new(),
            parameters: Parameters::new(),
        }
    }

    /// Sets the workflow stage this request belongs to.
    pub fn with_stage(mut self, stage: WorkflowStage) -> Self {
        self.stage = Some(stage);
        self
    }

    /// Adds a learning objective the request concerns.
    pub fn with_objective(mut self, objective: ObjectiveRef) -> Self {
        self.objectives.push(objective);
        self
    }

    /// Adds an engine-specific parameter. The key must not be empty.
    pub fn with_parameter(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, ContractError> {
        self.parameters
            .insert(required_text("parameter key", key)?, value.into());
        Ok(self)
    }

    pub fn id(&self) -> &RequestId {
        &self.id
    }

    pub fn engine(&self) -> &EngineId {
        &self.engine
    }

    pub fn capability(&self) -> &Capability {
        &self.capability
    }

    pub fn stage(&self) -> Option<WorkflowStage> {
        self.stage
    }

    pub fn objectives(&self) -> &[ObjectiveRef] {
        &self.objectives
    }

    pub fn parameters(&self) -> &Parameters {
        &self.parameters
    }
}

/// The result an engine returns for a completed request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseBody {
    Assessment(Assessment),
    Mastery(MasteryResult),
    /// Any other engine-defined output, such as generated activities.
    Data(Value),
}

/// Execution status of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseStatus {
    Completed(ResponseBody),
    /// The engine does not support the requested capability.
    Unsupported,
    /// The engine could not complete the request.
    Failed(String),
}

/// An engine's answer to an [`EngineRequest`].
///
/// Responses can only be built from the request they answer, so the request
/// id and engine always match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineResponse {
    request_id: RequestId,
    engine: EngineId,
    status: ResponseStatus,
}

impl EngineResponse {
    pub fn completed(request: &EngineRequest, body: ResponseBody) -> Self {
        Self::answer(request, ResponseStatus::Completed(body))
    }

    pub fn unsupported(request: &EngineRequest) -> Self {
        Self::answer(request, ResponseStatus::Unsupported)
    }

    /// Creates a failed response. `reason` must not be empty.
    pub fn failed(
        request: &EngineRequest,
        reason: impl Into<String>,
    ) -> Result<Self, ContractError> {
        let reason = required_text("failure reason", reason)?;
        Ok(Self::answer(request, ResponseStatus::Failed(reason)))
    }

    fn answer(request: &EngineRequest, status: ResponseStatus) -> Self {
        Self {
            request_id: request.id.clone(),
            engine: request.engine.clone(),
            status,
        }
    }

    pub fn request_id(&self) -> &RequestId {
        &self.request_id
    }

    pub fn engine(&self) -> &EngineId {
        &self.engine
    }

    pub fn status(&self) -> &ResponseStatus {
        &self.status
    }

    pub fn is_completed(&self) -> bool {
        matches!(self.status, ResponseStatus::Completed(_))
    }
}

// --- D. Evidence and Assessment ---------------------------------------------

/// Outcome of an assessment against one learning objective, as decided by
/// the assessing engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssessmentOutcome {
    Met,
    PartiallyMet,
    NotMet,
    /// The submission did not allow a judgement.
    Inconclusive,
}

impl AssessmentOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Met => "met",
            Self::PartiallyMet => "partially-met",
            Self::NotMet => "not-met",
            Self::Inconclusive => "inconclusive",
        }
    }
}

/// An engine's assessment of one student submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    objective: ObjectiveRef,
    submission: EvidenceRef,
    outcome: AssessmentOutcome,
    feedback: Option<String>,
    evidence: Vec<EvidenceRef>,
}

impl Assessment {
    /// Creates an assessment of `submission` against `objective`.
    pub fn new(
        objective: ObjectiveRef,
        submission: EvidenceRef,
        outcome: AssessmentOutcome,
    ) -> Self {
        Self {
            objective,
            submission,
            outcome,
            feedback: None,
            evidence: Vec::new(),
        }
    }

    /// Sets feedback for the student. It must not be empty.
    pub fn with_feedback(mut self, feedback: impl Into<String>) -> Result<Self, ContractError> {
        self.feedback = Some(required_text("feedback", feedback)?);
        Ok(self)
    }

    /// Adds supporting evidence beyond the submission itself.
    pub fn with_evidence(mut self, evidence: EvidenceRef) -> Self {
        self.evidence.push(evidence);
        self
    }

    pub fn objective(&self) -> &ObjectiveRef {
        &self.objective
    }

    pub fn submission(&self) -> &EvidenceRef {
        &self.submission
    }

    pub fn outcome(&self) -> AssessmentOutcome {
        self.outcome
    }

    pub fn feedback(&self) -> Option<&str> {
        self.feedback.as_deref()
    }

    pub fn evidence(&self) -> &[EvidenceRef] {
        &self.evidence
    }
}

// --- E. Mastery Result ------------------------------------------------------

/// Mastery status for one learning objective, as decided by the responsible
/// engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MasteryStatus {
    Mastered,
    Developing,
    NotMastered,
    /// The engine needs more evidence before deciding.
    InsufficientEvidence,
}

impl MasteryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mastered => "mastered",
            Self::Developing => "developing",
            Self::NotMastered => "not-mastered",
            Self::InsufficientEvidence => "insufficient-evidence",
        }
    }
}

/// An engine's mastery decision for one learning objective.
///
/// The platform stores this result as given and never re-evaluates it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasteryResult {
    objective: ObjectiveRef,
    status: MasteryStatus,
    evidence: Vec<EvidenceRef>,
    gaps: Vec<String>,
    next_action: Option<String>,
}

impl MasteryResult {
    /// Creates a mastery result.
    ///
    /// A [`MasteryStatus::Mastered`] result must reference at least one piece
    /// of evidence, so unverified conclusions cannot be reported as mastery.
    pub fn new(
        objective: ObjectiveRef,
        status: MasteryStatus,
        evidence: Vec<EvidenceRef>,
    ) -> Result<Self, ContractError> {
        if status == MasteryStatus::Mastered && evidence.is_empty() {
            return Err(ContractError::MasteryWithoutEvidence);
        }
        Ok(Self {
            objective,
            status,
            evidence,
            gaps: Vec::new(),
            next_action: None,
        })
    }

    /// Adds an identified learning gap. It must not be empty.
    pub fn with_gap(mut self, gap: impl Into<String>) -> Result<Self, ContractError> {
        self.gaps.push(required_text("learning gap", gap)?);
        Ok(self)
    }

    /// Sets the recommended next learning action. It must not be empty.
    pub fn with_next_action(mut self, action: impl Into<String>) -> Result<Self, ContractError> {
        self.next_action = Some(required_text("next action", action)?);
        Ok(self)
    }

    pub fn objective(&self) -> &ObjectiveRef {
        &self.objective
    }

    pub fn status(&self) -> MasteryStatus {
        self.status
    }

    pub fn evidence(&self) -> &[EvidenceRef] {
        &self.evidence
    }

    pub fn gaps(&self) -> &[String] {
        &self.gaps
    }

    pub fn next_action(&self) -> Option<&str> {
        self.next_action.as_deref()
    }
}

impl From<&Assessment> for Value {
    fn from(assessment: &Assessment) -> Self {
        Value::object([
            ("objective", assessment.objective.as_str().into()),
            ("submission", assessment.submission.as_str().into()),
            ("outcome", assessment.outcome.as_str().into()),
            ("feedback", assessment.feedback.clone().into()),
            ("evidence", evidence_list(&assessment.evidence)),
        ])
    }
}

impl From<&MasteryResult> for Value {
    fn from(result: &MasteryResult) -> Self {
        Value::object([
            ("objective", result.objective.as_str().into()),
            ("status", result.status.as_str().into()),
            ("evidence", evidence_list(&result.evidence)),
            (
                "gaps",
                Value::List(result.gaps.iter().map(|gap| gap.as_str().into()).collect()),
            ),
            ("next_action", result.next_action.clone().into()),
        ])
    }
}

fn evidence_list(evidence: &[EvidenceRef]) -> Value {
    Value::List(evidence.iter().map(|e| e.as_str().into()).collect())
}

// --- Engine interface -------------------------------------------------------

/// The interface every specialized engine exposes to the platform.
///
/// How an engine handles a request internally is entirely its own concern.
/// Engines are `Send` so the platform can serve requests from several threads.
pub trait Engine: Send {
    fn identity(&self) -> &EngineIdentity;

    fn capabilities(&self) -> &EngineCapabilities;

    /// Handles a request addressed to this engine.
    fn handle(&self, request: &EngineRequest) -> EngineResponse;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine_id(value: &str) -> EngineId {
        EngineId::new(value).unwrap()
    }

    fn capability(value: &str) -> Capability {
        Capability::new(value).unwrap()
    }

    fn objective(value: &str) -> ObjectiveRef {
        ObjectiveRef::new(value).unwrap()
    }

    fn evidence(value: &str) -> EvidenceRef {
        EvidenceRef::new(value).unwrap()
    }

    fn request(capability_name: &str) -> EngineRequest {
        EngineRequest::new(
            RequestId::new("req-1").unwrap(),
            engine_id("mathematics"),
            capability(capability_name),
        )
    }

    #[test]
    fn identity_is_created_from_valid_values() {
        let identity = EngineIdentity::new(
            engine_id("mathematics"),
            "Mathematics Engine",
            Version::new(1, 0, 0),
            "Mathematics",
        )
        .unwrap();

        assert_eq!(identity.id().as_str(), "mathematics");
        assert_eq!(identity.name(), "Mathematics Engine");
        assert_eq!(identity.version().to_string(), "1.0.0");
        assert_eq!(identity.domain(), "Mathematics");
    }

    #[test]
    fn identity_trims_and_rejects_blank_text() {
        let identity = EngineIdentity::new(
            engine_id("language"),
            "  Language Engine ",
            Version::new(0, 1, 0),
            "Language",
        )
        .unwrap();
        assert_eq!(identity.name(), "Language Engine");

        let blank_name = EngineIdentity::new(
            engine_id("language"),
            "  ",
            Version::new(1, 0, 0),
            "Language",
        );
        assert_eq!(blank_name, Err(ContractError::EmptyField("engine name")));

        let blank_domain =
            EngineIdentity::new(engine_id("language"), "Language", Version::new(1, 0, 0), "");
        assert_eq!(
            blank_domain,
            Err(ContractError::EmptyField("engine domain"))
        );
    }

    #[test]
    fn identifiers_are_validated() {
        assert!(EngineId::new("natural-sciences").is_ok());
        assert!(EngineId::new("social_sciences2").is_ok());
        assert_eq!(
            EngineId::new(""),
            Err(ContractError::EmptyField("engine id"))
        );

        for invalid in ["Mathematics", "2math", "-math", "math engine", "matemática"] {
            assert!(
                matches!(
                    EngineId::new(invalid),
                    Err(ContractError::InvalidIdentifier { .. })
                ),
                "{invalid} should be rejected"
            );
        }
        assert!(Capability::new("Evaluate Response").is_err());
    }

    #[test]
    fn references_reject_blank_values() {
        assert_eq!(
            ObjectiveRef::new(" "),
            Err(ContractError::EmptyField("objective reference"))
        );
        assert_eq!(
            EvidenceRef::new(""),
            Err(ContractError::EmptyField("evidence reference"))
        );
        assert_eq!(
            RequestId::new("\t"),
            Err(ContractError::EmptyField("request id"))
        );
        // References are opaque: any curriculum's naming scheme is accepted.
        assert!(ObjectiveRef::new("curriculum:grade-7/algebra#3").is_ok());
    }

    #[test]
    fn capabilities_are_engine_defined_and_deduplicated() {
        let capabilities = EngineCapabilities::new([
            capability("evaluate-response"),
            capability("generate-practice"),
            capability("evaluate-response"),
        ]);

        assert_eq!(capabilities.len(), 2);
        assert!(capabilities.supports(&capability("generate-practice")));
        assert!(!capabilities.supports(&capability("analyze-source-reliability")));
        assert!(EngineCapabilities::default().is_empty());
    }

    #[test]
    fn request_carries_task_and_engine_data() {
        let request = request("evaluate-response")
            .with_stage(WorkflowStage::Assessment)
            .with_objective(objective("obj-fractions"))
            .with_parameter("response", "3/4")
            .unwrap();

        assert_eq!(request.id().as_str(), "req-1");
        assert_eq!(request.engine().as_str(), "mathematics");
        assert_eq!(request.capability().as_str(), "evaluate-response");
        assert_eq!(request.stage(), Some(WorkflowStage::Assessment));
        assert_eq!(request.objectives(), [objective("obj-fractions")]);
        assert_eq!(request.parameters()["response"], "3/4");

        assert_eq!(
            request.with_parameter(" ", "x"),
            Err(ContractError::EmptyField("parameter key"))
        );
    }

    #[test]
    fn responses_are_correlated_with_their_request() {
        let request = request("generate-practice");

        let completed = EngineResponse::completed(
            &request,
            ResponseBody::Data(Value::object([("exercise", "2 + 2".into())])),
        );
        assert!(completed.is_completed());
        assert_eq!(completed.request_id(), request.id());
        assert_eq!(completed.engine(), request.engine());

        let unsupported = EngineResponse::unsupported(&request);
        assert_eq!(unsupported.status(), &ResponseStatus::Unsupported);
        assert!(!unsupported.is_completed());

        let failed = EngineResponse::failed(&request, "source unavailable").unwrap();
        assert_eq!(
            failed.status(),
            &ResponseStatus::Failed("source unavailable".into())
        );
        assert_eq!(
            EngineResponse::failed(&request, ""),
            Err(ContractError::EmptyField("failure reason"))
        );
    }

    #[test]
    fn assessment_links_objective_submission_and_evidence() {
        let assessment = Assessment::new(
            objective("obj-fractions"),
            evidence("submission-42"),
            AssessmentOutcome::PartiallyMet,
        )
        .with_evidence(evidence("worked-solution-42"))
        .with_feedback("Correct method; check the final simplification.")
        .unwrap();

        assert_eq!(assessment.objective(), &objective("obj-fractions"));
        assert_eq!(assessment.submission(), &evidence("submission-42"));
        assert_eq!(assessment.outcome(), AssessmentOutcome::PartiallyMet);
        assert_eq!(assessment.evidence(), [evidence("worked-solution-42")]);
        assert_eq!(
            assessment.feedback(),
            Some("Correct method; check the final simplification.")
        );

        let blank_feedback = Assessment::new(
            objective("obj-fractions"),
            evidence("submission-42"),
            AssessmentOutcome::Met,
        )
        .with_feedback("   ");
        assert_eq!(blank_feedback, Err(ContractError::EmptyField("feedback")));
    }

    #[test]
    fn mastery_result_reports_decision_gaps_and_next_action() {
        let result = MasteryResult::new(
            objective("obj-fractions"),
            MasteryStatus::Developing,
            vec![evidence("assessment-1")],
        )
        .unwrap()
        .with_gap("Simplifying fractions")
        .unwrap()
        .with_next_action("Practice simplification with visual models")
        .unwrap();

        assert_eq!(result.objective(), &objective("obj-fractions"));
        assert_eq!(result.status(), MasteryStatus::Developing);
        assert_eq!(result.evidence(), [evidence("assessment-1")]);
        assert_eq!(result.gaps(), ["Simplifying fractions"]);
        assert_eq!(
            result.next_action(),
            Some("Practice simplification with visual models")
        );
    }

    #[test]
    fn mastery_requires_evidence() {
        assert_eq!(
            MasteryResult::new(objective("obj-1"), MasteryStatus::Mastered, Vec::new()),
            Err(ContractError::MasteryWithoutEvidence)
        );
        assert!(
            MasteryResult::new(
                objective("obj-1"),
                MasteryStatus::Mastered,
                vec![evidence("assessment-1")]
            )
            .is_ok()
        );
        // Other statuses are valid without evidence.
        assert!(
            MasteryResult::new(
                objective("obj-1"),
                MasteryStatus::InsufficientEvidence,
                Vec::new()
            )
            .is_ok()
        );

        let result =
            MasteryResult::new(objective("obj-1"), MasteryStatus::NotMastered, Vec::new()).unwrap();
        assert_eq!(
            result.clone().with_gap(""),
            Err(ContractError::EmptyField("learning gap"))
        );
        assert_eq!(
            result.with_next_action(" "),
            Err(ContractError::EmptyField("next action"))
        );
    }

    fn echo(parameters: &Parameters) -> Value {
        Value::object(
            parameters
                .iter()
                .map(|(k, v)| (k.clone(), Value::from(v.as_str()))),
        )
    }

    /// Minimal engine used only to exercise the `Engine` interface.
    struct EchoEngine {
        identity: EngineIdentity,
        capabilities: EngineCapabilities,
    }

    impl Engine for EchoEngine {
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
            EngineResponse::completed(request, ResponseBody::Data(echo(request.parameters())))
        }
    }

    #[test]
    fn engine_interface_handles_supported_and_unsupported_requests() {
        let engine = EchoEngine {
            identity: EngineIdentity::new(
                engine_id("mathematics"),
                "Mathematics Engine",
                Version::new(1, 0, 0),
                "Mathematics",
            )
            .unwrap(),
            capabilities: EngineCapabilities::new([capability("generate-practice")]),
        };

        let supported = request("generate-practice")
            .with_parameter("topic", "fractions")
            .unwrap();
        let response = engine.handle(&supported);
        assert_eq!(
            response.status(),
            &ResponseStatus::Completed(ResponseBody::Data(echo(supported.parameters())))
        );

        let response = engine.handle(&request("evaluate-essay"));
        assert_eq!(response.status(), &ResponseStatus::Unsupported);
        assert_eq!(engine.identity().id().as_str(), "mathematics");
    }

    #[test]
    fn assessment_and_mastery_convert_to_values() {
        let assessment = Assessment::new(
            objective("obj-1"),
            evidence("s/1"),
            AssessmentOutcome::NotMet,
        )
        .with_feedback("Check the denominator.")
        .unwrap();
        let value = Value::from(&assessment);
        assert_eq!(
            value.get("outcome").and_then(Value::as_str),
            Some("not-met")
        );
        assert_eq!(value.get("submission").and_then(Value::as_str), Some("s/1"));

        let result = MasteryResult::new(
            objective("obj-1"),
            MasteryStatus::Mastered,
            vec![evidence("s/1"), evidence("s/2")],
        )
        .unwrap();
        let value = Value::from(&result);
        assert_eq!(
            value.get("status").and_then(Value::as_str),
            Some("mastered")
        );
        assert_eq!(
            value
                .get("evidence")
                .and_then(Value::as_list)
                .map(<[_]>::len),
            Some(2)
        );
    }
}
