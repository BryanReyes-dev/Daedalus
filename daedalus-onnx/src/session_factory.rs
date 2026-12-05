use ort::session::Session;
use std::path::Path;
use anyhow::Result;

pub struct SessionFactory;

impl SessionFactory {
    pub fn create_session<P: AsRef<Path>>(model_path: P) -> Result<Session> {
        let env = ort::init().build()?;
        let session = Session::builder(&env)?
            .commit_from_file(model_path.as_ref())?;
        Ok(session)
    }

    pub fn create_session_from_file<P: AsRef<Path>>(model_path: P) -> Result<Session> {
        let env = ort::init().build()?;
        let session = Session::builder(&env)?
            .commit_from_file(model_path.as_ref())?;
        Ok(session)
    }
}

