use std::path::PathBuf;
use std::fs;

pub struct ModelLoader {
    pub path: PathBuf,
}

impl ModelLoader {
    pub fn new(path: &str) -> Result<Self, std::io::Error> {
        let path_buf = PathBuf::from(path);
        if !path_buf.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Model file not found at: {:?}", path_buf),
            ));
        }
        Ok(ModelLoader { path: path_buf })
    }

    pub fn load_bytes(&self) -> Result<Vec<u8>, std::io::Error> {
        fs::read(&self.path)
    }
}

pub struct ModelData {
    pub loader: ModelLoader,
}

impl ModelData {
    pub fn new(path: &str) -> Result<Self, std::io::Error> {
        Ok(ModelData {
            loader: ModelLoader::new(path)?,
        })
    }

    pub fn load_model(&self) -> Result<Vec<u8>, std::io::Error> {
        self.loader.load_bytes()
    }
}
