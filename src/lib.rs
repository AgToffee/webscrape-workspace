//! Workspace orchestrator for managing multiple scrape projects.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub config_path: PathBuf,
    pub output_dir: PathBuf,
    pub status: ProjectStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectStatus { Idle, Running { progress: f64 }, Completed, Failed { error: String } }

pub struct Workspace { projects: HashMap<String, Project> }

impl Workspace {
    pub fn new() -> Self { Self { projects: HashMap::new() } }

    pub fn add_project(&mut self, name: &str, config: PathBuf, output: PathBuf) {
        self.projects.insert(name.into(), Project { name: name.into(), config_path: config, output_dir: output, status: ProjectStatus::Idle });
    }

    pub fn remove_project(&mut self, name: &str) -> Option<Project> { self.projects.remove(name) }

    pub fn get(&self, name: &str) -> Option<&Project> { self.projects.get(name) }

    pub fn list(&self) -> Vec<&Project> { self.projects.values().collect() }

    pub fn set_status(&mut self, name: &str, status: ProjectStatus) {
        if let Some(p) = self.projects.get_mut(name) { p.status = status; }
    }

    pub fn running_count(&self) -> usize {
        self.projects.values().filter(|p| matches!(p.status, ProjectStatus::Running { .. })).count()
    }

    pub fn completed_count(&self) -> usize {
        self.projects.values().filter(|p| matches!(p.status, ProjectStatus::Completed)).count()
    }

    pub fn to_json(&self) -> anyhow::Result<String> { Ok(serde_json::to_string_pretty(&self.projects.values().collect::<Vec<_>>())?) }
}
