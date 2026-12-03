use std::any::Any;

pub trait CiLibrary: Send + Sync {
    fn as_any(&self) -> &dyn Any;
}

pub struct CiLibraryBox<T>(pub T);

impl<T> CiLibrary for CiLibraryBox<T>
where
    T: Any + Send + Sync,
{
    fn as_any(&self) -> &dyn Any {
        &self.0
    }
}
