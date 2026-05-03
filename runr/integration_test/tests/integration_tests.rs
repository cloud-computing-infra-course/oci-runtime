pub mod container;

use container::ValidationContainer;

async fn run(test_path: &'static str) -> anyhow::Result<()> {
    ValidationContainer::run_validation(test_path)
        .await?
        .assert_success()
}

#[tokio::test]
async fn build_image() -> anyhow::Result<()> {
    let _ = ValidationContainer::build_image().await?;
    Ok(())
}

#[tokio::test]
async fn default() -> anyhow::Result<()> {
    run("validation/default/default.t").await
}

#[tokio::test]
async fn create() -> anyhow::Result<()> {
    run("validation/create/create.t").await
}

#[tokio::test]
async fn state() -> anyhow::Result<()> {
    run("validation/state/state.t").await
}

#[tokio::test]
async fn start() -> anyhow::Result<()> {
    run("validation/start/start.t").await
}

#[tokio::test]
async fn delete() -> anyhow::Result<()> {
    run("validation/delete/delete.t").await
}

#[tokio::test]
async fn kill() -> anyhow::Result<()> {
    run("validation/kill/kill.t").await
}

#[tokio::test]
async fn hostname() -> anyhow::Result<()> {
    run("validation/hostname/hostname.t").await
}

#[tokio::test]
async fn process() -> anyhow::Result<()> {
    run("validation/process/process.t").await
}
