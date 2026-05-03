use anyhow::{Context, Result};
use std::time::Duration;
use testcontainers::{
    GenericBuildableImage, GenericImage, ImageExt,
    core::{CgroupnsMode, WaitFor, wait::ExitWaitStrategy},
    runners::{AsyncBuilder, AsyncRunner},
};

const TEST_IMAGE_NAME: &str = if cfg!(debug_assertions) {
    "runr-validation-debug"
} else {
    "runr-validation-release"
};
const TEST_IMAGE_TAG: &str = "latest";

const DOCKERFILE: &str = r#"
FROM golang:1.26.1-alpine3.23 AS runtime-tools
RUN apk add --no-cache git make tar
RUN git clone https://github.com/qDmk/runtime-tools.git /runtime-tools \
    && cd /runtime-tools \
    && git checkout 418a871c44761cd0a761c7093b57cbadd9367347 \
    && CGO_ENABLED=0 make runtimetest validation-executables \
    && rm -rf .git

FROM alpine:3.23
RUN apk add --no-cache tar
WORKDIR /runtime-tools
ENV RUNTIME=/usr/local/bin/runr
COPY --from=runtime-tools /runtime-tools /runtime-tools
COPY runr /usr/local/bin/runr
"#;

#[derive(Debug)]
pub struct ValidationOutput {
    pub test_path: String,
    pub exit_code: i64,
    pub stdout: String,
    pub stderr: String,
    pub log: String,
}

impl ValidationOutput {
    pub fn assert_success(&self) -> Result<()> {
        println!("=== RUNR LOG ===\n {}", self.log);
        println!("=== TEST STDOUT ===\n {}", self.stdout);
        println!("=== TEST STDERR ===\n {}", self.stderr);

        if self.stdout.lines().any(|line| line.starts_with("not ok")) {
            anyhow::bail!(
                "validation test {} failed: some tests failed",
                self.test_path,
            );
        }

        if self.exit_code != 0 {
            anyhow::bail!(
                "validation test {} failed with exit code {}",
                self.test_path,
                self.exit_code,
            );
        }

        Ok(())
    }
}

pub struct ValidationContainer;

impl ValidationContainer {
    pub async fn build_image() -> Result<GenericImage> {
        let runr_binary_path = env!("CARGO_BIN_FILE_RUNR_runr");

        let image = GenericBuildableImage::new(TEST_IMAGE_NAME, TEST_IMAGE_TAG)
            .with_dockerfile_string(DOCKERFILE)
            .with_file(runr_binary_path, "runr")
            .build_image()
            .await
            .context("build validation image")?;

        Ok(image)
    }

    pub async fn run_validation(test_path: &'static str) -> Result<ValidationOutput> {
        let log_level = std::env::var("RUNR_LOG").unwrap_or("debug".to_string());
        let backtrace = std::env::var("RUNR_BACKTRACE").unwrap_or("0".to_string());

        let image = Self::build_image().await?;
        let container = image
            .with_cmd([test_path])
            .with_privileged(true)
            .with_cgroupns_mode(CgroupnsMode::Private)
            .with_startup_timeout(Duration::from_secs(180))
            .with_env_var("RUNR_LOG", log_level)
            .with_env_var("RUNR_BACKTRACE", &backtrace)
            .with_env_var("RUST_BACKTRACE", &backtrace)
            .with_env_var("RUST_LIB_BACKTRACE", &backtrace)
            .with_ready_conditions(vec![WaitFor::exit(ExitWaitStrategy::new())])
            .start()
            .await
            .context(test_path)?;

        let stdout = container
            .stdout_to_vec()
            .await
            .context("read validation stdout")?;
        let stderr = container
            .stderr_to_vec()
            .await
            .context("read validation stderr")?;
        let exit_code = container
            .exit_code()
            .await
            .context("read validation exit code")?
            .context("validation container should have exited")?;

        let log = container.copy_file_from("/runr.log", Vec::new()).await?;

        Ok(ValidationOutput {
            test_path: test_path.to_string(),
            exit_code,
            stdout: String::from_utf8_lossy(&stdout).to_string(),
            stderr: String::from_utf8_lossy(&stderr).to_string(),
            log: String::from_utf8_lossy(&log).to_string(),
        })
    }
}
