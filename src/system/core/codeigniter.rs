use crate::application::config::autoload::CiAutoloadConfig;
use crate::application::config::database::CiDatabaseConfig;
use crate::system::{
    CiCache, CiConfig, CiController, CiControllerContext, CiControllerServices, CiDatabase,
    CiError, CiFileCache, CiHelpers, CiHooks, CiInput, CiLanguage, CiLoader, CiProfiler,
    CiSecurity, CiSessionStore, CiValidation, CiViewContext, CiViewRenderer, HookPhase,
    RouterConfig, register_core_helpers_with_index,
};
use actix_web::{
    HttpRequest, HttpResponse,
    http::header::{CONTENT_TYPE, SET_COOKIE},
    web::Bytes,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct CiApplication {
    pub config: CiConfig,
    pub router: RouterConfig,
    pub autoload: CiAutoloadConfig,
    pub database_config: CiDatabaseConfig,
    pub language: CiLanguage,
    pub cache: CiCache,
    pub file_cache: Option<CiFileCache>,
    loader: CiLoader,
    hooks: CiHooks,
    helpers: CiHelpers,
    views: CiViewRenderer,
    sessions: CiSessionStore,
    database: Option<Arc<dyn CiDatabase>>,
    security: CiSecurity,
    profiler: CiProfiler,
}

impl Default for CiApplication {
    fn default() -> Self {
        let mut config = CiConfig::from_file("CodeIgniter-3.1.13/application/config/config.php")
            .unwrap_or_default();
        let environment_config = CiConfig::from_env();
        if std::env::var("CI_BASE_URL").is_ok() {
            config.base_url = environment_config.base_url;
        }
        if std::env::var("CI_INDEX_PAGE").is_ok() {
            config.index_page = environment_config.index_page;
        }
        if std::env::var("CI_LANGUAGE").is_ok() {
            config.language = environment_config.language;
        }
        if std::env::var("CI_CHARSET").is_ok() {
            config.charset = environment_config.charset;
        }
        if std::env::var("CI_URL_SUFFIX").is_ok() {
            config.url_suffix = environment_config.url_suffix;
        }
        if std::env::var("CI_TRANSLATE_URI_DASHES").is_ok() {
            config.translate_uri_dashes = environment_config.translate_uri_dashes;
        }
        if std::env::var("CI_ENABLE_HOOKS").is_ok() {
            config.enable_hooks = environment_config.enable_hooks;
        }
        if std::env::var("CI_ENABLE_QUERY_STRINGS").is_ok() {
            config.enable_query_strings = environment_config.enable_query_strings;
        }
        if std::env::var("CI_CONTROLLER_TRIGGER").is_ok() {
            config.controller_trigger = environment_config.controller_trigger;
        }
        if std::env::var("CI_FUNCTION_TRIGGER").is_ok() {
            config.function_trigger = environment_config.function_trigger;
        }
        if std::env::var("CI_DIRECTORY_TRIGGER").is_ok() {
            config.directory_trigger = environment_config.directory_trigger;
        }
        let router =
            RouterConfig::from_file_with_env("CodeIgniter-3.1.13/application/config/routes.php")
                .unwrap_or_else(|_| RouterConfig::from_env());
        let autoload =
            CiAutoloadConfig::from_file("CodeIgniter-3.1.13/application/config/autoload.php")
                .unwrap_or_default();
        let database_config = CiDatabaseConfig::from_file_with_env(
            "CodeIgniter-3.1.13/application/config/database.php",
        )
        .unwrap_or_default();
        let mut language = CiLanguage::default();
        for name in &autoload.language {
            let filename = if name.ends_with(".php") {
                name.clone()
            } else {
                format!("{name}_lang.php")
            };
            let application_path = format!(
                "CodeIgniter-3.1.13/application/language/{}/{}",
                config.language, filename
            );
            let system_path = format!(
                "CodeIgniter-3.1.13/system/language/{}/{}",
                config.language, filename
            );
            let _ = language
                .load_file(&application_path)
                .or_else(|_| language.load_file(&system_path));
        }
        let mut helpers = CiHelpers::default();
        register_core_helpers_with_index(
            &mut helpers,
            config.base_url.clone(),
            config.index_page.clone(),
        );
        let mut loader = CiLoader::default();
        for library in &autoload.libraries {
            loader.register_library(library.clone());
        }
        for model in &autoload.models {
            loader.register_model(model.clone());
        }
        let database = autoload
            .libraries
            .iter()
            .any(|library| library.eq_ignore_ascii_case("database"))
            .then(|| database_config.connect().ok().map(Arc::from))
            .flatten();
        let file_cache = if config.cache_path.is_empty() {
            None
        } else {
            CiFileCache::new(config.cache_path.clone()).ok()
        };
        Self {
            config,
            router,
            autoload,
            database_config,
            language,
            cache: CiCache::new(),
            file_cache,
            loader,
            hooks: CiHooks::default(),
            helpers,
            views: CiViewRenderer::default(),
            sessions: CiSessionStore::new(),
            database,
            security: CiSecurity::default(),
            profiler: CiProfiler::new(),
        }
    }
}

impl CiApplication {
    pub fn register_controller(
        &mut self,
        name: impl Into<String>,
        controller: impl CiController + 'static,
    ) {
        self.loader.register_controller(name, controller);
    }

    pub fn register_route(&mut self, pattern: impl Into<String>, target: impl Into<String>) {
        self.router.register_route(pattern, target);
    }

    pub fn register_library(&mut self, name: impl Into<String>) {
        self.loader.register_library(name);
    }

    pub fn register_library_instance(
        &mut self,
        name: impl Into<String>,
        library: impl std::any::Any + Send + Sync + 'static,
    ) {
        self.loader.register_library_instance(name, library);
    }

    pub fn library(&self, name: &str) -> Option<std::sync::Arc<dyn crate::system::CiLibrary>> {
        self.loader.library(name)
    }

    pub fn register_model(&mut self, name: impl Into<String>) {
        self.loader.register_model(name);
    }

    pub fn register_model_instance(
        &mut self,
        name: impl Into<String>,
        model: impl crate::system::CiModel + 'static,
    ) {
        self.loader.register_model_instance(name, model);
    }

    pub fn model(&self, name: &str) -> Option<std::sync::Arc<dyn crate::system::CiModel>> {
        self.loader.model(name)
    }

    pub fn connect_database(&mut self) -> Result<(), CiError> {
        let database = self.database_config.connect().map_err(CiError::Internal)?;
        self.database = Some(Arc::from(database));
        Ok(())
    }

    pub fn database(&self) -> Option<Arc<dyn CiDatabase>> {
        self.database.clone()
    }

    pub fn with_transaction<T, F>(&self, operation: F) -> Result<T, String>
    where
        F: FnOnce(&dyn CiDatabase) -> Result<T, String>,
    {
        let database = self
            .database
            .as_ref()
            .ok_or_else(|| "Database is not connected".to_owned())?;
        database.begin()?;
        match operation(database.as_ref()) {
            Ok(value) => match database.commit() {
                Ok(()) => Ok(value),
                Err(error) => {
                    let _ = database.rollback();
                    Err(error)
                }
            },
            Err(error) => {
                let _ = database.rollback();
                Err(error)
            }
        }
    }

    pub fn lang(&self, key: &str) -> String {
        self.language.get(key)
    }

    pub fn load_language_file(&mut self, name: &str) -> Result<(), CiError> {
        let filename = if name.ends_with(".php") {
            name.to_owned()
        } else {
            format!("{name}_lang.php")
        };
        let path = format!(
            "CodeIgniter-3.1.13/system/language/{}/{}",
            self.config.language, filename
        );
        self.language.load_file(path).map_err(CiError::Internal)
    }

    pub fn register_hook<F>(&mut self, phase: HookPhase, hook: F)
    where
        F: Fn(&CiInput) -> Result<(), CiError> + Send + Sync + 'static,
    {
        self.hooks.register(phase, hook);
    }

    pub fn register_helper<F>(&mut self, name: impl Into<String>, helper: F)
    where
        F: Fn(&[String]) -> Result<String, CiError> + Send + Sync + 'static,
    {
        self.helpers.register(name, helper);
    }

    pub fn call_helper(&self, name: &str, args: &[String]) -> Result<String, CiError> {
        self.helpers.call(name, args)
    }

    pub fn register_view<F>(&mut self, name: impl Into<String>, view: F)
    where
        F: Fn(&CiViewContext) -> Result<String, CiError> + Send + Sync + 'static,
    {
        self.views.register(name, view);
    }

    pub fn render_view(&self, name: &str, context: &CiViewContext) -> Result<String, CiError> {
        self.views.render(name, context)
    }

    pub async fn dispatch(
        &self,
        request: HttpRequest,
        body: Bytes,
    ) -> Result<HttpResponse, CiError> {
        let input = CiInput::from_request(&request).with_body(body.to_vec());
        let session = self.sessions.load_or_create(
            request
                .cookie("ci_session")
                .as_ref()
                .map(|cookie| cookie.value()),
        )?;
        if self.config.enable_hooks {
            self.hooks.run(HookPhase::PreSystem, &input)?;
        }
        let route_path = if self.config.url_suffix.is_empty() {
            input.path().to_owned()
        } else {
            input
                .path()
                .strip_suffix(&self.config.url_suffix)
                .unwrap_or(input.path())
                .to_owned()
        };
        let route = if self.config.enable_query_strings {
            self.router.resolve_query_strings(
                &route_path,
                input.get(&self.config.controller_trigger),
                input.get(&self.config.function_trigger),
            )
        } else {
            self.router.resolve(&route_path)
        }
        .ok_or(CiError::NotFound)?;
        if self.config.enable_hooks {
            self.hooks.run(HookPhase::PreController, &input)?;
        }
        let override_route = self
            .router
            .not_found_override
            .as_deref()
            .and_then(|target| self.router.resolve_target(target));
        let dispatch = |route: &crate::system::RouteMatch| {
            let controller = self
                .loader
                .controller(&route.controller)
                .ok_or(CiError::NotFound)?;
            let context = CiControllerContext::new(
                input.clone(),
                route.segments.clone(),
                session.id().to_owned(),
                CiControllerServices {
                    helpers: self.helpers.clone(),
                    views: self.views.clone(),
                    sessions: self.sessions.clone(),
                    cache: self.cache.clone(),
                    language: self.language.clone(),
                    validation: std::sync::Arc::new(std::sync::Mutex::new(CiValidation::default())),
                    database: self.database.clone(),
                    libraries: self.loader.libraries(),
                    javascript: crate::system::CiJavascript::new(),
                    security: self.security.clone(),
                    profiler: self.profiler.clone(),
                },
            );
            self.profiler
                .mark(format!("controller:{}::{}", route.controller, route.method));
            controller.dispatch_with_context(&route.method, &context)
        };
        let response = match dispatch(&route) {
            Ok(response) => response,
            Err(CiError::NotFound) => override_route
                .as_ref()
                .filter(|fallback| **fallback != route)
                .map_or(Err(CiError::NotFound), dispatch)?,
            Err(error) => return Err(error),
        };
        if self.config.enable_hooks {
            self.hooks.run(HookPhase::PostController, &input)?;
        }
        let response = if self.config.enable_hooks {
            self.hooks.apply_display_override(&input, response)?
        } else {
            response
        };
        let response = if response.has_header(&CONTENT_TYPE) {
            response
        } else {
            response.header(
                CONTENT_TYPE,
                format!("text/html; charset={}", self.config.charset),
            )
        };
        session.commit()?;
        let _ = self.helpers.call("base_url", &[])?;
        if self.config.enable_hooks {
            self.hooks.run(HookPhase::PostSystem, &input)?;
        }
        Ok(response
            .header(SET_COOKIE, session.cookie_header())
            .into_response())
    }
}
