//! Engine registry and capability-based request routing.
//!
//! The registry holds registered engines and forwards each request to the
//! engine it names. It checks only identity and declared capabilities; it
//! never inspects request content or makes educational decisions.

use std::collections::BTreeMap;
use std::fmt;

use crate::contracts::{Engine, EngineId, EngineIdentity, EngineRequest, EngineResponse};

/// Error returned by registry operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// An engine with this identifier is already registered.
    DuplicateEngine(EngineId),
    /// No engine with this identifier is registered.
    UnknownEngine(EngineId),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateEngine(id) => write!(f, "engine `{id}` is already registered"),
            Self::UnknownEngine(id) => write!(f, "engine `{id}` is not registered"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// The set of engines available to the platform, keyed by engine id.
#[derive(Default)]
pub struct EngineRegistry {
    engines: BTreeMap<EngineId, Box<dyn Engine>>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an engine under its identity's id.
    ///
    /// Fails if an engine with the same id is already registered; the existing
    /// engine is kept.
    pub fn register(&mut self, engine: impl Engine + 'static) -> Result<(), RegistryError> {
        let id = engine.identity().id().clone();
        if self.engines.contains_key(&id) {
            return Err(RegistryError::DuplicateEngine(id));
        }
        self.engines.insert(id, Box::new(engine));
        Ok(())
    }

    /// Returns the engine registered under `id`.
    pub fn get(&self, id: &EngineId) -> Option<&dyn Engine> {
        self.engines.get(id).map(|engine| engine.as_ref())
    }

    /// Returns the identities of all registered engines, ordered by id.
    pub fn identities(&self) -> impl Iterator<Item = &EngineIdentity> {
        self.engines.values().map(|engine| engine.identity())
    }

    pub fn len(&self) -> usize {
        self.engines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.engines.is_empty()
    }

    /// Routes a request to the engine it names.
    ///
    /// If the engine does not declare the requested capability, an
    /// `Unsupported` response is returned without calling the engine. An
    /// unknown engine is a routing error rather than an engine response.
    pub fn route(&self, request: &EngineRequest) -> Result<EngineResponse, RegistryError> {
        let engine = self
            .get(request.engine())
            .ok_or_else(|| RegistryError::UnknownEngine(request.engine().clone()))?;

        if !engine.capabilities().supports(request.capability()) {
            return Ok(EngineResponse::unsupported(request));
        }
        Ok(engine.handle(request))
    }
}

impl fmt::Debug for EngineRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.engines.keys()).finish()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::contracts::{
        Capability, EngineCapabilities, RequestId, ResponseBody, ResponseStatus, Version,
    };
    use crate::value::Value;

    /// Test engine that echoes its id and counts how often it is called.
    struct TestEngine {
        identity: EngineIdentity,
        capabilities: EngineCapabilities,
        calls: Arc<AtomicUsize>,
    }

    impl TestEngine {
        fn new(id: &str, name: &str, capabilities: &[&str]) -> Self {
            Self {
                identity: EngineIdentity::new(
                    EngineId::new(id).unwrap(),
                    name,
                    Version::new(1, 0, 0),
                    name,
                )
                .unwrap(),
                capabilities: EngineCapabilities::new(
                    capabilities.iter().map(|c| Capability::new(*c).unwrap()),
                ),
                calls: Arc::default(),
            }
        }
    }

    impl Engine for TestEngine {
        fn identity(&self) -> &EngineIdentity {
            &self.identity
        }

        fn capabilities(&self) -> &EngineCapabilities {
            &self.capabilities
        }

        fn handle(&self, request: &EngineRequest) -> EngineResponse {
            self.calls.fetch_add(1, Ordering::Relaxed);
            EngineResponse::completed(
                request,
                ResponseBody::Data(Value::object([(
                    "handled-by",
                    Value::from(self.identity.id().to_string()),
                )])),
            )
        }
    }

    fn id(value: &str) -> EngineId {
        EngineId::new(value).unwrap()
    }

    fn request(engine: &str, capability: &str) -> EngineRequest {
        EngineRequest::new(
            RequestId::new("req-1").unwrap(),
            id(engine),
            Capability::new(capability).unwrap(),
        )
    }

    fn registry() -> EngineRegistry {
        let mut registry = EngineRegistry::new();
        registry
            .register(TestEngine::new(
                "mathematics",
                "Mathematics",
                &["generate-practice"],
            ))
            .unwrap();
        registry
            .register(TestEngine::new(
                "language",
                "Language",
                &["evaluate-response"],
            ))
            .unwrap();
        registry
    }

    #[test]
    fn registers_engines() {
        let mut registry = EngineRegistry::new();
        assert!(registry.is_empty());

        registry
            .register(TestEngine::new("mathematics", "Mathematics", &[]))
            .unwrap();

        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn rejects_duplicate_engine_ids_and_keeps_the_original() {
        let mut registry = registry();

        let result = registry.register(TestEngine::new("mathematics", "Impostor", &[]));

        assert_eq!(
            result,
            Err(RegistryError::DuplicateEngine(id("mathematics")))
        );
        assert_eq!(registry.len(), 2);
        assert_eq!(
            registry.get(&id("mathematics")).unwrap().identity().name(),
            "Mathematics"
        );
    }

    #[test]
    fn looks_up_engines_by_id() {
        let registry = registry();

        let engine = registry.get(&id("language")).unwrap();
        assert_eq!(engine.identity().id(), &id("language"));
        assert!(registry.get(&id("technology")).is_none());
    }

    #[test]
    fn lists_registered_identities_in_id_order() {
        let registry = registry();

        let ids: Vec<&str> = registry
            .identities()
            .map(|identity| identity.id().as_str())
            .collect();

        assert_eq!(ids, ["language", "mathematics"]);
    }

    #[test]
    fn routes_request_to_the_named_engine() {
        let registry = registry();
        let request = request("mathematics", "generate-practice");

        let response = registry.route(&request).unwrap();

        assert_eq!(response.request_id(), request.id());
        assert_eq!(response.engine(), &id("mathematics"));
        assert_eq!(
            response.status(),
            &ResponseStatus::Completed(ResponseBody::Data(Value::object([(
                "handled-by",
                Value::from("mathematics")
            )])))
        );
    }

    #[test]
    fn unsupported_capability_is_answered_without_calling_the_engine() {
        let engine = TestEngine::new("mathematics", "Mathematics", &["generate-practice"]);
        let calls = Arc::clone(&engine.calls);
        let mut registry = EngineRegistry::new();
        registry.register(engine).unwrap();

        let request = request("mathematics", "evaluate-response");
        let response = registry.route(&request).unwrap();

        assert_eq!(response.status(), &ResponseStatus::Unsupported);
        assert_eq!(response.request_id(), request.id());
        assert_eq!(response.engine(), &id("mathematics"));
        assert_eq!(calls.load(Ordering::Relaxed), 0);

        registry
            .route(&self::request("mathematics", "generate-practice"))
            .unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn unknown_engine_is_a_routing_error() {
        let registry = registry();

        let result = registry.route(&request("technology", "generate-practice"));

        assert_eq!(result, Err(RegistryError::UnknownEngine(id("technology"))));
    }
}
