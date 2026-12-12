use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use crate::models::{Entry, Request, RequestError, Response, id};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Workspace {
    pub requests: Vec<SavedRequest>,
    pub folders: Vec<Folder>,
    pub active_request_id: Option<String>,
    pub environments: Vec<Environment>,
    pub active_environment_id: Option<String>,
    pub global_variables: Vec<Entry>,
    pub sidebar_width: f32,
    pub drag_scale: f32,
    pub settings: Settings,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            folders: Vec::new(),
            active_request_id: None,
            environments: Vec::new(),
            active_environment_id: None,
            global_variables: Vec::new(),
            sidebar_width: 320.0,
            drag_scale: 55.0,
            settings: Settings::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Insertion<'a> {
    Before(&'a str),
    After(&'a str),
    End,
}

impl<'a> Insertion<'a> {
    fn anchor(self) -> Option<&'a str> {
        match self {
            Self::Before(id) | Self::After(id) => Some(id),
            Self::End => None,
        }
    }

    fn index<'b>(self, mut ids: impl ExactSizeIterator<Item = &'b str>) -> usize {
        let end = ids.len();
        self.anchor()
            .and_then(|anchor| ids.position(|id| id == anchor))
            .map_or(end, |index| {
                index + usize::from(matches!(self, Self::After(_)))
            })
    }
}

impl Workspace {
    pub fn request(&self, id: &str) -> Option<&SavedRequest> {
        self.requests.iter().find(|item| item.id == id)
    }

    pub fn request_mut(&mut self, id: &str) -> Option<&mut SavedRequest> {
        self.requests.iter_mut().find(|item| item.id == id)
    }

    pub fn active_request(&self) -> Option<&SavedRequest> {
        self.request(self.active_request_id.as_deref()?)
    }

    pub fn create_request(&mut self, folder_id: Option<&str>) -> String {
        let request = SavedRequest::new();
        let id = request.id.clone();
        self.requests.push(request);
        self.move_request(&id, folder_id, Insertion::End);
        self.active_request_id = Some(id.clone());
        id
    }

    pub fn delete_request(&mut self, id: &str) {
        self.requests.retain(|item| item.id != id);
        for folder in &mut self.folders {
            folder.requests.retain(|item| item != id);
        }
        if self.active_request_id.as_deref() == Some(id) {
            self.active_request_id = self.requests.last().map(|item| item.id.clone());
        }
    }

    pub fn move_request(&mut self, id: &str, folder_id: Option<&str>, insertion: Insertion<'_>) {
        if insertion.anchor() == Some(id)
            || !self.requests.iter().any(|item| item.id == id)
            || folder_id.is_some_and(|id| !self.folders.iter().any(|folder| folder.id == id))
        {
            return;
        }

        for folder in &mut self.folders {
            folder.requests.retain(|item| item != id);
        }
        if let Some(folder) = self
            .folders
            .iter_mut()
            .find(|f| Some(f.id.as_str()) == folder_id)
        {
            let index = insertion.index(folder.requests.iter().map(String::as_str));
            folder.requests.insert(index, id.to_owned());
            folder.expanded = true;
        } else if let Some(index) = self.requests.iter().position(|item| item.id == id) {
            let item = self.requests.remove(index);
            let index = insertion.index(self.requests.iter().map(|item| item.id.as_str()));
            self.requests.insert(index, item);
        }
    }

    pub fn environment(&self, id: &str) -> Option<&Environment> {
        self.environments.iter().find(|item| item.id == id)
    }

    pub fn environment_mut(&mut self, id: &str) -> Option<&mut Environment> {
        self.environments.iter_mut().find(|item| item.id == id)
    }

    pub fn set_folder_name(&mut self, target: Option<&str>, name: &str) -> Result<()> {
        ensure!(!name.is_empty(), "Enter a value to continue.");
        let lowercase = name.to_lowercase();
        ensure!(
            !self.folders.iter().any(|folder| {
                Some(folder.id.as_str()) != target && folder.name.to_lowercase() == lowercase
            }),
            "A folder with that name already exists."
        );
        if let Some(target) = target {
            if let Some(folder) = self.folders.iter_mut().find(|folder| folder.id == target) {
                folder.name = name.into();
            }
        } else {
            self.folders.push(Folder {
                id: id(),
                name: name.into(),
                expanded: true,
                requests: Vec::new(),
            });
        }
        Ok(())
    }

    pub fn delete_folder(&mut self, id: &str) {
        self.folders.retain(|folder| folder.id != id);
    }

    pub fn set_environment_name(
        &mut self,
        target: Option<&str>,
        name: &str,
    ) -> Result<Option<String>> {
        ensure!(!name.is_empty(), "Enter a value to continue.");
        let lowercase = name.to_lowercase();
        ensure!(
            !self.environments.iter().any(|env| {
                Some(env.id.as_str()) != target && env.name.to_lowercase() == lowercase
            }),
            "An environment with that name already exists."
        );
        if let Some(target) = target {
            if let Some(env) = self.environment_mut(target) {
                env.name = name.into();
            }
            return Ok(None);
        }
        let id = id();
        self.environments.push(Environment {
            id: id.clone(),
            name: name.into(),
            variables: Vec::new(),
        });
        self.active_environment_id = Some(id.clone());
        Ok(Some(id))
    }

    pub fn delete_environment(&mut self, id: &str) {
        self.environments.retain(|env| env.id != id);
        if self.active_environment_id.as_deref() == Some(id) {
            self.active_environment_id = None;
        }
    }

    pub fn variables(&self) -> BTreeMap<String, String> {
        let environment = self
            .active_environment_id
            .as_deref()
            .and_then(|id| self.environment(id));
        self.global_variables
            .iter()
            .chain(environment.into_iter().flat_map(|env| &env.variables))
            .filter(|variable| variable.enabled && !variable.key.trim().is_empty())
            .map(|variable| (variable.key.trim().to_owned(), variable.value.clone()))
            .collect()
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SavedRequest {
    pub id: String,
    pub name: String,
    pub request: Request,
    pub responses: Vec<Arc<HistoryItem>>,
    pub selected_response_id: Option<String>,
}

impl Default for SavedRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl SavedRequest {
    fn new() -> Self {
        Self {
            id: id(),
            name: "Request".into(),
            request: Request::default(),
            responses: Vec::new(),
            selected_response_id: None,
        }
    }

    pub fn selected_response(&self) -> Option<&Arc<HistoryItem>> {
        self.responses
            .iter()
            .find(|item| Some(&item.id) == self.selected_response_id.as_ref())
            .or_else(|| self.responses.first())
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub expanded: bool,
    pub requests: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Environment {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub variables: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
pub struct HistoryItem {
    pub id: String,
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<Response>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RequestError>,
}

impl HistoryItem {
    pub fn new(result: Result<Response, RequestError>) -> Arc<Self> {
        let (response, error) = match result {
            Ok(response) => (Some(response), None),
            Err(error) => (None, Some(error)),
        };
        Arc::new(Self {
            id: id(),
            timestamp: now_ms(),
            response,
            error,
        })
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: Appearance,
    pub light_theme: String,
    pub dark_theme: String,
    #[serde(alias = "autoUpdate")]
    pub check_for_updates: bool,
    pub reduce_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Appearance::Light,
            light_theme: "erynthis-light".into(),
            dark_theme: "erynthis-dark".into(),
            check_for_updates: false,
            reduce_motion: false,
        }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Light,
    Dark,
    System,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_edits_reject_duplicate_names_and_keep_environment_selection_consistent() {
        let mut workspace = Workspace::default();
        workspace.set_folder_name(None, "Personal").unwrap();
        assert!(workspace.set_folder_name(None, "personal").is_err());
        let folder = workspace.folders[0].id.clone();
        workspace
            .set_folder_name(Some(&folder), "PERSONAL")
            .unwrap();
        let request = workspace.create_request(Some(&folder));
        workspace.delete_folder(&folder);
        assert!(workspace.request(&request).is_some());

        let env = workspace
            .set_environment_name(None, "Local")
            .unwrap()
            .unwrap();
        assert_eq!(
            workspace.active_environment_id.as_deref(),
            Some(env.as_str())
        );
        assert!(workspace.set_environment_name(None, "local").is_err());
        workspace.set_environment_name(Some(&env), "LOCAL").unwrap();
        assert_eq!(workspace.environment(&env).unwrap().name, "LOCAL");
        workspace.delete_environment(&env);
        assert!(workspace.active_environment_id.is_none());
    }

    #[test]
    fn deleting_another_request_keeps_selection_and_moving_removes_old_membership() {
        let mut workspace = Workspace::default();
        let first = workspace.create_request(None);
        let active = workspace.create_request(None);
        workspace.folders.push(Folder {
            id: "folder".into(),
            name: "Folder".into(),
            expanded: false,
            requests: vec![active.clone()],
        });
        workspace.delete_request(&first);
        assert_eq!(
            workspace.active_request_id.as_deref(),
            Some(active.as_str())
        );
        let moving = workspace.create_request(None);
        workspace.move_request(&moving, Some("folder"), Insertion::Before(&active));
        assert_eq!(
            workspace.folders[0].requests,
            [moving.clone(), active.clone()]
        );
        workspace.move_request(&moving, Some("folder"), Insertion::After(&active));
        assert_eq!(
            workspace.folders[0].requests,
            [active.clone(), moving.clone()]
        );
        workspace.move_request(&active, None, Insertion::End);
        assert_eq!(workspace.active_request_id, Some(moving.clone()));
        workspace.move_request(&moving, None, Insertion::End);
        assert!(workspace.folders[0].requests.is_empty());
    }
}
