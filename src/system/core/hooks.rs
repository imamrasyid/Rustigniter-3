use super::{CiError, CiInput, CiOutput};
use std::sync::Arc;

type Hook = Arc<dyn Fn(&CiInput) -> Result<(), CiError> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookPhase {
    PreSystem,
    PreController,
    PostController,
    DisplayOverride,
    PostSystem,
}

#[derive(Clone, Default)]
pub struct CiHooks {
    pre_system: Vec<Hook>,
    pre_controller: Vec<Hook>,
    post_controller: Vec<Hook>,
    display_override: Vec<Hook>,
    post_system: Vec<Hook>,
}

impl CiHooks {
    pub fn register<F>(&mut self, phase: HookPhase, hook: F)
    where
        F: Fn(&CiInput) -> Result<(), CiError> + Send + Sync + 'static,
    {
        let hook: Hook = Arc::new(hook);
        match phase {
            HookPhase::PreSystem => self.pre_system.push(hook),
            HookPhase::PreController => self.pre_controller.push(hook),
            HookPhase::PostController => self.post_controller.push(hook),
            HookPhase::DisplayOverride => self.display_override.push(hook),
            HookPhase::PostSystem => self.post_system.push(hook),
        }
    }

    pub fn run(&self, phase: HookPhase, input: &CiInput) -> Result<(), CiError> {
        let hooks = match phase {
            HookPhase::PreSystem => &self.pre_system,
            HookPhase::PreController => &self.pre_controller,
            HookPhase::PostController => &self.post_controller,
            HookPhase::DisplayOverride => &self.display_override,
            HookPhase::PostSystem => &self.post_system,
        };
        for hook in hooks {
            hook(input)?;
        }
        Ok(())
    }

    pub fn apply_display_override(
        &self,
        input: &CiInput,
        output: CiOutput,
    ) -> Result<CiOutput, CiError> {
        self.run(HookPhase::DisplayOverride, input)?;
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test;
    use std::sync::{Arc, Mutex};

    #[actix_web::test]
    async fn runs_hooks_in_the_registered_phase() {
        let request = test::TestRequest::get().uri("/").to_http_request();
        let input = CiInput::from_request(&request);
        let called = Arc::new(Mutex::new(false));
        let called_by_hook = called.clone();
        let mut hooks = CiHooks::default();
        hooks.register(HookPhase::PreController, move |_| {
            *called_by_hook.lock().expect("test mutex is not poisoned") = true;
            Ok(())
        });

        hooks.run(HookPhase::PreController, &input).unwrap();
        assert!(*called.lock().expect("test mutex is not poisoned"));
    }
}
