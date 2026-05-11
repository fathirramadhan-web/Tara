use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub artifacts_dir: PathBuf,
    pub apks_dir: PathBuf,
    pub reports_dir: PathBuf,
    pub frontend_dir: PathBuf,
    pub default_step_timeout_ms: u64,
}

impl AppConfig {
    pub fn from_root(root: impl AsRef<Path>, host: String, port: u16) -> anyhow::Result<Self> {
        let root = root.as_ref().to_path_buf();
        let data_dir = root.join("data");
        let artifacts_dir = data_dir.join("artifacts");
        let apks_dir = data_dir.join("apks");
        let reports_dir = data_dir.join("reports");
        let db_path = data_dir.join("tara.db");
        let frontend_dir = root.join("frontend").join("dist");

        std::fs::create_dir_all(&data_dir)?;
        std::fs::create_dir_all(&artifacts_dir)?;
        std::fs::create_dir_all(&apks_dir)?;
        std::fs::create_dir_all(&reports_dir)?;

        Ok(Self {
            host,
            port,
            data_dir,
            db_path,
            artifacts_dir,
            apks_dir,
            reports_dir,
            frontend_dir,
            default_step_timeout_ms: 10_000,
        })
    }

    pub fn ensure_run_artifact_dir(&self, run_id: &str) -> anyhow::Result<PathBuf> {
        let dir = self.artifacts_dir.join(run_id);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}
