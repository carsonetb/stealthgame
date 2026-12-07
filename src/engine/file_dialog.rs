use std::path::PathBuf;

use bevy::{
    ecs::{
        schedule::ScheduleConfigs,
        system::{ScheduleSystem, SystemId},
    },
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, futures_lite::future},
};
use rfd::FileDialog;

#[derive(Component)]
pub struct SaveFile {
    task: Task<Option<PathBuf>>,
    contents: String,
}

#[derive(Component)]
pub struct LoadFile {
    task: Task<Option<PathBuf>>,
}

pub fn spawn_save_dialog(commands: &mut Commands, contents: String) {
    let threads = AsyncComputeTaskPool::get();
    let task = threads.spawn(async move {
        FileDialog::new()
            .set_directory(std::env::current_dir().unwrap().join("assets"))
            .set_can_create_directories(true)
            .save_file()
    });
    commands.spawn(SaveFile { task, contents });
}

fn poll_save_file(mut commands: Commands, mut tasks: Query<(Entity, &mut SaveFile)>) {
    for (entity, mut save) in tasks {
        if let Some(result) = future::block_on(future::poll_once(&mut save.task)) {
            if let Some(result) = result {
                std::fs::write(result, &save.contents);
            }
            commands.entity(entity).remove::<SaveFile>();
        }
    }
}

pub fn spawn_load_dialog(commands: &mut Commands) -> Entity {
    let threads = AsyncComputeTaskPool::get();
    let task = threads.spawn(async move {
        FileDialog::new()
            .set_directory(std::env::current_dir().unwrap().join("assets"))
            .set_can_create_directories(true)
            .pick_file()
    });

    commands.spawn(LoadFile { task }).id()
}

pub fn poll_load_file(load: &mut LoadFile) -> Option<PathBuf> {
    future::block_on(future::poll_once(&mut load.task))?
}

pub struct FileDialogPlugin;

impl Plugin for FileDialogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, poll_save_file);
    }
}
