use crate::system::{
    CiCache, CiDatabase, CiError, CiHelpers, CiInput, CiJavascript, CiLanguage, CiLibrary,
    CiOutput, CiProfiler, CiSecurity, CiSessionStore, CiValidation, CiViewContext, CiViewRenderer,
};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct CiControllerContext {
    input: CiInput,
    params: Vec<String>,
    sessions: CiSessionStore,
    session_id: String,
    cache: CiCache,
    language: CiLanguage,
    validation: Arc<Mutex<CiValidation>>,
    database: Option<Arc<dyn CiDatabase>>,
    libraries: std::collections::HashMap<String, Arc<dyn CiLibrary>>,
    javascript: CiJavascript,
    security: CiSecurity,
    profiler: CiProfiler,
    helpers: CiHelpers,
    views: CiViewRenderer,
}

#[derive(Clone)]
pub struct CiControllerServices {
    pub helpers: CiHelpers,
    pub views: CiViewRenderer,
    pub sessions: CiSessionStore,
    pub cache: CiCache,
    pub language: CiLanguage,
    pub validation: Arc<Mutex<CiValidation>>,
    pub database: Option<Arc<dyn CiDatabase>>,
    pub libraries: std::collections::HashMap<String, Arc<dyn CiLibrary>>,
    pub javascript: CiJavascript,
    pub security: CiSecurity,
    pub profiler: CiProfiler,
}

impl CiControllerContext {
    pub(crate) fn new(
        input: CiInput,
        params: Vec<String>,
        session_id: String,
        services: CiControllerServices,
    ) -> Self {
        Self {
            input,
            params,
            sessions: services.sessions,
            session_id,
            cache: services.cache,
            language: services.language,
            validation: services.validation,
            database: services.database,
            libraries: services.libraries,
            javascript: services.javascript,
            security: services.security,
            profiler: services.profiler,
            helpers: services.helpers,
            views: services.views,
        }
    }

    pub fn input(&self) -> &CiInput {
        &self.input
    }

    pub fn params(&self) -> &[String] {
        &self.params
    }

    pub fn param(&self, index: usize) -> Option<&str> {
        self.params.get(index).map(String::as_str)
    }

    pub fn session_get(&self, key: &str) -> Result<Option<String>, CiError> {
        Ok(self
            .sessions
            .load(&self.session_id)?
            .get(key)
            .map(str::to_owned))
    }

    pub fn session_set(
        &self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<(), CiError> {
        let mut session = self.sessions.load(&self.session_id)?;
        session.set(key, value);
        session.commit()
    }

    pub fn session_remove(&self, key: &str) -> Result<Option<String>, CiError> {
        let mut session = self.sessions.load(&self.session_id)?;
        let value = session.remove(key);
        session.commit()?;
        Ok(value)
    }

    pub fn session_set_flashdata(
        &self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<(), CiError> {
        let mut session = self.sessions.load(&self.session_id)?;
        session.set_flashdata(key, value);
        session.commit()
    }

    pub fn session_flashdata(&self, key: &str) -> Result<Option<String>, CiError> {
        Ok(self
            .sessions
            .load(&self.session_id)?
            .flashdata(key)
            .map(str::to_owned))
    }

    pub fn session_keep_flashdata(&self, key: &str) -> Result<(), CiError> {
        let mut session = self.sessions.load(&self.session_id)?;
        session.keep_flashdata(key);
        session.commit()
    }

    pub fn cache_get(&self, key: &str) -> Option<String> {
        self.cache.get(key)
    }

    pub fn cache_save(&self, key: impl Into<String>, value: impl Into<String>, ttl: u64) -> bool {
        self.cache.save(key, value, ttl)
    }

    pub fn cache_delete(&self, key: &str) -> bool {
        self.cache.delete(key)
    }

    pub fn lang(&self, key: &str) -> String {
        self.language.get(key)
    }

    pub fn validate(&self, field: &str, value: &str, rules: &str) -> bool {
        self.validation
            .lock()
            .map(|mut validation| validation.validate(field, value, rules))
            .unwrap_or(false)
    }

    pub fn validation_error(&self, field: &str) -> Option<String> {
        self.validation
            .lock()
            .ok()
            .and_then(|validation| validation.error(field).map(str::to_owned))
    }

    pub fn database(&self) -> Option<Arc<dyn CiDatabase>> {
        self.database.clone()
    }

    pub fn library(&self, name: &str) -> Option<Arc<dyn CiLibrary>> {
        self.libraries.get(name).cloned()
    }

    pub fn javascript(&self) -> CiJavascript {
        self.javascript.clone()
    }

    pub fn security(&self) -> &CiSecurity {
        &self.security
    }

    pub fn profiler(&self) -> CiProfiler {
        self.profiler.clone()
    }

    pub fn call_helper(&self, name: &str, args: &[String]) -> Result<String, CiError> {
        self.helpers.call(name, args)
    }

    pub fn view(&self, name: &str, context: &CiViewContext) -> Result<CiOutput, CiError> {
        Ok(CiOutput::new(self.views.render(name, context)?))
    }

    pub fn output(&self, body: impl Into<String>) -> CiOutput {
        CiOutput::new(body)
    }
}

pub trait CiController: Send + Sync {
    fn dispatch(&self, method: &str, input: &CiInput) -> Result<CiOutput, CiError>;

    fn dispatch_with_context(
        &self,
        method: &str,
        context: &CiControllerContext,
    ) -> Result<CiOutput, CiError> {
        self.dispatch(method, context.input())
    }
}
