use super::controller::CiController;
use super::model::CiModel;
use crate::system::libraries::driver::{CiLibrary, CiLibraryBox};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct CiLoader {
    controllers: HashMap<String, Arc<dyn CiController>>,
    libraries: HashSet<String>,
    models: HashSet<String>,
    model_instances: HashMap<String, Arc<dyn CiModel>>,
    library_instances: HashMap<String, Arc<dyn CiLibrary>>,
}

impl CiLoader {
    pub fn register_controller(
        &mut self,
        name: impl Into<String>,
        controller: impl CiController + 'static,
    ) {
        self.controllers.insert(name.into(), Arc::new(controller));
    }

    pub fn controller(&self, name: &str) -> Option<Arc<dyn CiController>> {
        self.controllers.get(name).cloned()
    }

    pub fn register_library(&mut self, name: impl Into<String>) {
        self.libraries.insert(name.into());
    }

    pub fn has_library(&self, name: &str) -> bool {
        self.libraries.contains(name)
    }

    pub fn register_model(&mut self, name: impl Into<String>) {
        self.models.insert(name.into());
    }

    pub fn has_model(&self, name: &str) -> bool {
        self.models.contains(name)
    }

    pub fn register_model_instance(
        &mut self,
        name: impl Into<String>,
        model: impl CiModel + 'static,
    ) {
        let name = name.into();
        self.models.insert(name.clone());
        self.model_instances.insert(name, Arc::new(model));
    }

    pub fn model(&self, name: &str) -> Option<Arc<dyn CiModel>> {
        self.model_instances.get(name).cloned()
    }

    pub fn register_library_instance(
        &mut self,
        name: impl Into<String>,
        library: impl std::any::Any + Send + Sync + 'static,
    ) {
        let name = name.into();
        self.libraries.insert(name.clone());
        self.library_instances
            .insert(name, Arc::new(CiLibraryBox(library)));
    }

    pub fn library(&self, name: &str) -> Option<Arc<dyn CiLibrary>> {
        self.library_instances.get(name).cloned()
    }

    pub fn libraries(&self) -> HashMap<String, Arc<dyn CiLibrary>> {
        self.library_instances.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct CiViewContext {
    values: HashMap<String, String>,
}

impl CiViewContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.values.insert(name.into(), value.into());
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }
}

type View = Arc<dyn Fn(&CiViewContext) -> Result<String, CiError> + Send + Sync>;

#[derive(Clone, Default)]
pub struct CiViewRenderer {
    views: HashMap<String, View>,
}

impl CiViewRenderer {
    pub fn register<F>(&mut self, name: impl Into<String>, view: F)
    where
        F: Fn(&CiViewContext) -> Result<String, CiError> + Send + Sync + 'static,
    {
        self.views.insert(name.into(), Arc::new(view));
    }

    pub fn render(&self, name: &str, context: &CiViewContext) -> Result<String, CiError> {
        self.views
            .get(name)
            .ok_or_else(|| CiError::Internal(format!("View not found: {name}")))?(context)
    }
}

use super::CiError;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::{CiError, CiInput, CiOutput};

    struct TestController;

    impl CiController for TestController {
        fn dispatch(&self, method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
            Ok(CiOutput::new(method))
        }
    }

    #[test]
    fn registers_and_loads_controller() {
        let mut loader = CiLoader::default();
        loader.register_controller("test", TestController);
        assert!(loader.controller("test").is_some());
        assert!(loader.controller("missing").is_none());
    }

    #[test]
    fn tracks_ci3_library_and_model_names() {
        let mut loader = CiLoader::default();
        loader.register_library("session");
        loader.register_model("user_model");
        assert!(loader.has_library("session"));
        assert!(loader.has_model("user_model"));
    }

    struct UserModel;

    impl CiModel for UserModel {
        fn table(&self) -> &str {
            "users"
        }
    }

    #[test]
    fn registers_and_retrieves_model_instances() {
        let mut loader = CiLoader::default();
        loader.register_model_instance("user_model", UserModel);
        assert_eq!(loader.model("user_model").unwrap().table(), "users");
    }

    struct MailLibrary {
        pub name: &'static str,
    }

    #[test]
    fn registers_and_downcasts_library_instances() {
        let mut loader = CiLoader::default();
        loader.register_library_instance("mail", MailLibrary { name: "smtp" });
        let library = loader.library("mail").unwrap();
        assert_eq!(
            library.as_any().downcast_ref::<MailLibrary>().unwrap().name,
            "smtp"
        );
    }

    #[test]
    fn renders_registered_view_with_context() {
        let mut renderer = CiViewRenderer::default();
        renderer.register("greeting", |context| {
            Ok(format!(
                "Hello, {}!",
                context.get("name").unwrap_or("guest")
            ))
        });
        let context = CiViewContext::new().with("name", "Rust");
        assert_eq!(
            renderer.render("greeting", &context).unwrap(),
            "Hello, Rust!"
        );
    }

    #[test]
    fn missing_view_is_an_error() {
        let renderer = CiViewRenderer::default();
        let error = renderer
            .render("missing", &CiViewContext::new())
            .unwrap_err();
        assert_eq!(error.to_string(), "View not found: missing");
    }
}
