use semver::Version;
use std::sync::mpsc::Sender;
use std::thread;
use update_rs::{GitHubSource, Release, UpdateManager, RESUME_FLAG};

#[derive(Debug)]
pub enum UpdateMessage {
    Available(String),
    UpToDate,
    CheckFailed(String),
    RestartRequested,
    InstallFailed(String),
}

fn update_manager() -> UpdateManager<GitHubSource> {
    UpdateManager::new(
        GitHubSource::new("Zakii360/RustyRecords", "RustyRecords.exe")
            .with_release_tag_prefix("v"),
    )
}

fn create_runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("Could not start the update runtime: {error}"))
}

async fn latest_update(
    manager: &UpdateManager<GitHubSource>,
) -> Result<Option<Release>, String> {
    let current_version = Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|error| format!("The installed application version is invalid: {error}"))?;

    let releases = manager
        .get_releases()
        .await
        .map_err(|error| format!("GitHub Releases could not be checked: {error}"))?;

    Ok(Release::get_latest(releases.iter().filter(|release| {
        release.get_variant().is_some()
            && !release.prerelease
            && release.version > current_version
    }))
    .cloned())
}

pub fn check_for_updates(sender: Sender<UpdateMessage>) -> Result<(), String> {
    thread::Builder::new()
        .name("rustyrecords-update-check".to_owned())
        .spawn(move || {
            let result = create_runtime()
                .and_then(|runtime| runtime.block_on(latest_update(&update_manager())));

            let message = match result {
                Ok(Some(release)) => UpdateMessage::Available(release.version.to_string()),
                Ok(None) => UpdateMessage::UpToDate,
                Err(error) => UpdateMessage::CheckFailed(error),
            };

            let _ = sender.send(message);
        })
        .map(|_| ())
        .map_err(|error| format!("Could not start the update check: {error}"))
}

pub fn install_update(
    sender: Sender<UpdateMessage>,
    expected_version: String,
) -> Result<(), String> {
    thread::Builder::new()
        .name("rustyrecords-update-install".to_owned())
        .spawn(move || {
            let result = create_runtime().and_then(|runtime| {
                runtime.block_on(async {
                    let manager = update_manager();
                    let releases = manager
                        .get_releases()
                        .await
                        .map_err(|error| format!("GitHub Releases could not be checked: {error}"))?;

                    let release = releases
                        .iter()
                        .find(|release| {
                            release.version.to_string() == expected_version
                                && release.get_variant().is_some()
                        })
                        .ok_or_else(|| {
                            "That release is no longer available. Check for updates again."
                                .to_owned()
                        })?;

                    manager
                        .update(release)
                        .await
                        .map_err(|error| format!("The update could not be installed: {error}"))
                        .and_then(|started| {
                            if started {
                                Ok(())
                            } else {
                                Err("The updater did not start".to_owned())
                            }
                        })
                })
            });

            let message = match result {
                Ok(()) => UpdateMessage::RestartRequested,
                Err(error) => UpdateMessage::InstallFailed(error),
            };

            let _ = sender.send(message);
        })
        .map(|_| ())
        .map_err(|error| format!("Could not start the updater: {error}"))
}

pub fn resume_from_args() -> Result<bool, String> {
    let arguments: Vec<String> = std::env::args().collect();
    let Some(index) = arguments.iter().position(|argument| argument == RESUME_FLAG) else {
        return Ok(false);
    };

    let state = arguments
        .get(index + 1)
        .ok_or_else(|| "The update resume data is missing".to_owned())?;

    let runtime = create_runtime()?;
    runtime
        .block_on(update_manager().resume_from_arg(state))
        .map_err(|error| format!("The update could not be resumed: {error}"))
}
