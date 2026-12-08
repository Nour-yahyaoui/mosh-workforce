//! Local disk storage for `mosh-desk`:
//! - `.mosh-desk/state.json`              — server config, chats, activity, usage
//! - `.mosh-desk/skills/`                 — uploaded skill files
//! - `.mosh-desk/memory/<chat_id>.json`   — saved local memory per chat
//! - `.mosh-desk/workspaces/<chat_id>/`   — generated code/HTML artifacts

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::models::{
    ActivityEntry, AgentRunOutput, ArtifactFile, ChatMessage, DeskChat, DeskPersistedState,
    LocalChatMemory, MemoryTurn, OrchestrationRun, SkillFile, SkillRef, UsageStats,
};

pub struct DeskStorage {
    pub data_dir: PathBuf,
    pub agents_dir: PathBuf,
    pub registry_dir: PathBuf,
    pub state: Mutex<DeskPersistedState>,
    pub skills: Mutex<Vec<SkillFile>>,
    pub runs: Mutex<HashMap<String, OrchestrationRun>>,
    identity: Mutex<Option<(String,String)>>,
}

impl DeskStorage {
    pub async fn init(data_dir: PathBuf, agents_dir: PathBuf, registry_dir: PathBuf) -> std::io::Result<Self> {
        tokio::fs::create_dir_all(&data_dir).await?;
        tokio::fs::create_dir_all(data_dir.join("skills")).await?;
        tokio::fs::create_dir_all(data_dir.join("memory")).await?;
        tokio::fs::create_dir_all(data_dir.join("workspaces")).await?;
        tokio::fs::create_dir_all(&agents_dir).await?;

        let state_path = data_dir.join("state.json");
        let loaded_state = match tokio::fs::read_to_string(&state_path).await {
            Ok(raw) => serde_json::from_str::<DeskPersistedState>(&raw).unwrap_or_default(),
            Err(_) => DeskPersistedState::default(),
        };

        let skills_meta_path = data_dir.join("skills_index.json");
        let loaded_skills = match tokio::fs::read_to_string(&skills_meta_path).await {
            Ok(raw) => serde_json::from_str::<Vec<SkillFile>>(&raw).unwrap_or_default(),
            Err(_) => Vec::new(),
        };

        let mut initial_runs = HashMap::new();
        for ch in &loaded_state.chats {
            for m in &ch.messages {
                if let Some(r) = &m.run {
                    initial_runs.insert(r.id.clone(), r.clone());
                }
            }
        }

        Ok(Self {
            data_dir,
            agents_dir,
            registry_dir,
            state: Mutex::new(loaded_state),
            skills: Mutex::new(loaded_skills),
            runs: Mutex::new(initial_runs),
            identity:Mutex::new(None),
        })
    }

    async fn flush_state_inner(data_dir: &Path, st: &DeskPersistedState) {
        if let Ok(raw) = serde_json::to_string_pretty(st) {
            let _ = tokio::fs::write(data_dir.join("state.json"), raw).await;
        }
    }

    async fn flush_skills_inner(data_dir: &Path, sk: &[SkillFile]) {
        if let Ok(raw) = serde_json::to_string_pretty(sk) {
            let _ = tokio::fs::write(data_dir.join("skills_index.json"), raw).await;
        }
    }

    pub async fn snapshot(&self) -> DeskPersistedState {
        let mut state=self.state.lock().await.clone();
        if let Some((user,token))=&*self.identity.lock().await{state.user=user.clone();state.token=token.clone();}
        state
    }

    pub async fn set_identity(&self,user:&str,token:&str){*self.identity.lock().await=Some((user.to_owned(),token.to_owned()));}
    pub async fn set_account_brain(&self,brain:&str){let mut state=self.state.lock().await;state.brain_url=brain.to_owned();state.token.clear();}
    pub async fn next_id(&self) -> u64 {
        let mut st = self.state.lock().await;
        let id = st.next_id;
        st.next_id += 1;
        id
    }

    pub async fn record_activity(&self, action: &str, target: &str, summary: &str) {
        let mut st = self.state.lock().await;
        let id = st.next_id;
        st.next_id += 1;
        let now = chrono::Utc::now().timestamp_millis();
        let entry = ActivityEntry {
            id,
            ts: now,
            user: if st.user.trim().is_empty() {
                "local".to_string()
            } else {
                st.user.clone()
            },
            action: action.to_string(),
            target: target.to_string(),
            summary: summary.chars().take(240).collect(),
        };
        st.activity.insert(0, entry);
        st.activity.truncate(500);
        st.usage.last_active = now;
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn clear_activity(&self) {
        let mut st = self.state.lock().await;
        st.activity.clear();
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn reset_usage(&self) {
        let mut st = self.state.lock().await;
        st.usage = UsageStats::default();
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn update_config(&self, brain_url: Option<String>, token: Option<String>, user: Option<String>) -> DeskPersistedState {
        let mut st = self.state.lock().await;
        if let Some(u) = brain_url {
            let trimmed = u.trim().trim_end_matches('/').to_string();
            st.brain_url = if trimmed.is_empty() {
                "https://mosh-workforce.onrender.com".to_string()
            } else {
                trimmed
            };
        }
        if let Some(t) = token {
            st.token = t.trim().to_string();
        }
        if let Some(usr) = user {
            let u = usr.trim().to_string();
            st.user = if u.is_empty() { "local".to_string() } else { u };
        }
        Self::flush_state_inner(&self.data_dir, &st).await;
        st.clone()
    }

    // ---- Skills ----------------------------------------------------------

    pub async fn save_skill(&self, name: &str, content: &str) -> SkillFile {
        let clean_name = sanitize_filename(name);
        let id = format!("skill-{}", &Uuid::new_v4().to_string()[..8]);
        let skill = SkillFile {
            id: id.clone(),
            name: clean_name.clone(),
            size: content.len(),
            content: content.to_string(),
            uploaded_at: chrono::Utc::now().timestamp_millis(),
        };
        let disk_path = self.data_dir.join("skills").join(format!("{}_{}", id, clean_name));
        let _ = tokio::fs::write(disk_path, content).await;

        {
            let mut sk = self.skills.lock().await;
            sk.insert(0, skill.clone());
            sk.truncate(100);
            Self::flush_skills_inner(&self.data_dir, &sk).await;
        }
        {
            let mut st = self.state.lock().await;
            st.usage.skills_uploaded += 1;
            st.usage.last_active = chrono::Utc::now().timestamp_millis();
            Self::flush_state_inner(&self.data_dir, &st).await;
        }
        self.record_activity("skill.upload", &clean_name, &format!("{} bytes", content.len()))
            .await;
        skill
    }

    pub async fn list_skills(&self) -> Vec<SkillRef> {
        let sk = self.skills.lock().await;
        sk.iter()
            .map(|s| SkillRef {
                id: s.id.clone(),
                name: s.name.clone(),
                size: s.size,
            })
            .collect()
    }

    pub async fn get_skills_by_ids(&self, ids: &[String]) -> Vec<SkillFile> {
        let sk = self.skills.lock().await;
        if ids.is_empty() {
            return Vec::new();
        }
        sk.iter()
            .filter(|s| ids.iter().any(|wanted| wanted == &s.id))
            .cloned()
            .collect()
    }

    pub async fn delete_skill(&self, id: &str) {
        let mut sk = self.skills.lock().await;
        sk.retain(|s| s.id != id);
        Self::flush_skills_inner(&self.data_dir, &sk).await;
    }

    // ---- Chats & Local Memory -------------------------------------------

    pub async fn create_chat(&self, session_id: String, title: &str) -> DeskChat {
        let id = format!("chat-{}", &Uuid::new_v4().to_string()[..8]);
        let now = chrono::Utc::now().timestamp_millis();
        let chat = DeskChat {
            workspace_id: None,
            id: id.clone(),
            session_id,
            title: title.to_string(),
            messages: Vec::new(),
            updated_at: now,
        };
        {
            let mut st = self.state.lock().await;
            st.chats.insert(0, chat.clone());
            Self::flush_state_inner(&self.data_dir, &st).await;
        }
        let mem = LocalChatMemory {
            chat_id: id.clone(),
            ..Default::default()
        };
        self.save_memory(&mem).await;
        chat
    }

    pub async fn get_chat(&self, chat_id: &str) -> Option<DeskChat> {
        let st = self.state.lock().await;
        st.chats.iter().find(|c| c.id == chat_id).cloned()
    }

    pub async fn delete_chat(&self, chat_id: &str) -> Option<String> {
        let session_id = {
            let mut st = self.state.lock().await;
            let sid = st
                .chats
                .iter()
                .find(|c| c.id == chat_id && !c.session_id.is_empty())
                .map(|c| c.session_id.clone());
            st.chats.retain(|c| c.id != chat_id);
            Self::flush_state_inner(&self.data_dir, &st).await;
            sid
        };
        let _ = tokio::fs::remove_file(
            self.data_dir
                .join("memory")
                .join(format!("{}.json", sanitize_filename(chat_id))),
        )
        .await;
        session_id
    }

    pub async fn append_chat_message(&self, chat_id: &str, msg: ChatMessage) {
        let mut st = self.state.lock().await;
        if let Some(chat) = st.chats.iter_mut().find(|c| c.id == chat_id) {
            if chat.title == "New chat" && msg.role == "user" && !msg.text.trim().is_empty() {
                chat.title = msg.text.chars().take(42).collect();
            }
            chat.messages.push(msg);
            chat.updated_at = chrono::Utc::now().timestamp_millis();
        }
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn update_chat_message<F>(&self, chat_id: &str, msg_id: u64, mut f: F)
    where
        F: FnMut(&mut ChatMessage),
    {
        let mut st = self.state.lock().await;
        if let Some(chat) = st.chats.iter_mut().find(|c| c.id == chat_id) {
            if let Some(m) = chat.messages.iter_mut().find(|m| m.id == msg_id) {
                f(m);
                chat.updated_at = chrono::Utc::now().timestamp_millis();
            }
        }
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn set_chat_session_id(&self, chat_id: &str, session_id: &str) {
        let mut st = self.state.lock().await;
        if let Some(chat) = st.chats.iter_mut().find(|c| c.id == chat_id) {
            chat.session_id = session_id.to_string();
        }
        Self::flush_state_inner(&self.data_dir, &st).await;
    }

    pub async fn load_memory(&self, chat_id: &str) -> LocalChatMemory {
        let path = self
            .data_dir
            .join("memory")
            .join(format!("{}.json", sanitize_filename(chat_id)));
        match tokio::fs::read_to_string(&path).await {
            Ok(raw) => serde_json::from_str::<LocalChatMemory>(&raw).unwrap_or_else(|_| LocalChatMemory {
                chat_id: chat_id.to_string(),
                ..Default::default()
            }),
            Err(_) => LocalChatMemory {
                chat_id: chat_id.to_string(),
                ..Default::default()
            },
        }
    }

    pub async fn save_memory(&self, mem: &LocalChatMemory) {
        let path = self
            .data_dir
            .join("memory")
            .join(format!("{}.json", sanitize_filename(&mem.chat_id)));
        if let Ok(raw) = serde_json::to_string_pretty(mem) {
            let _ = tokio::fs::write(path, raw).await;
        }
    }

    pub async fn append_memory_turn(&self, chat_id: &str, role: &str, author: &str, content: &str, skill_ids: &[String]) {
        let mut mem = self.load_memory(chat_id).await;
        mem.turns.push(MemoryTurn {
            role: role.to_string(),
            author: author.to_string(),
            content: content.to_string(),
            ts: chrono::Utc::now().timestamp_millis(),
        });
        if mem.turns.len() > 60 {
            let drop = mem.turns.len() - 60;
            mem.turns.drain(0..drop);
        }
        for sid in skill_ids {
            if !mem.skill_ids.contains(sid) {
                mem.skill_ids.push(sid.clone());
            }
        }
        self.save_memory(&mem).await;
    }

    pub async fn append_agent_output(&self, chat_id: &str, out: AgentRunOutput, artifacts: &[ArtifactFile]) {
        let mut mem = self.load_memory(chat_id).await;
        mem.agent_outputs.push(out);
        for a in artifacts {
            if !mem.artifacts.iter().any(|x| x.name == a.name) {
                mem.artifacts.push(a.clone());
            }
        }
        self.save_memory(&mem).await;
    }

    // ---- Workspace Artifacts --------------------------------------------

    pub async fn save_artifact(&self, chat_id: &str, filename: &str, lang: &str, content: &str, source_agent: &str) -> ArtifactFile {
        let clean_chat = sanitize_filename(chat_id);
        let clean_name = sanitize_filename(filename);
        let dir = self.data_dir.join("workspaces").join(&clean_chat);
        let _ = tokio::fs::create_dir_all(&dir).await;
        let _ = tokio::fs::write(dir.join(&clean_name), content).await;
        ArtifactFile {
            name: format!("{}/{}", clean_chat, clean_name),
            lang: lang.to_string(),
            size: content.len(),
            source_agent: source_agent.to_string(),
        }
    }

    pub async fn list_workspace_files(&self) -> Vec<String> {
        let mut files = Vec::new();
        let ws = self.data_dir.join("workspaces");
        if let Ok(mut rd) = tokio::fs::read_dir(&ws).await {
            while let Ok(Some(entry)) = rd.next_entry().await {
                if let Ok(ft) = entry.file_type().await {
                    if ft.is_dir() {
                        let sub_name = entry.file_name().to_string_lossy().to_string();
                        if let Ok(mut sub) = tokio::fs::read_dir(entry.path()).await {
                            while let Ok(Some(f)) = sub.next_entry().await {
                                if let Ok(fft) = f.file_type().await {
                                    if fft.is_file() {
                                        files.push(format!(
                                            "workspace:{}/{}",
                                            sub_name,
                                            f.file_name().to_string_lossy()
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let sk = self.skills.lock().await;
        for s in sk.iter() {
            files.push(format!("skill:{}_{}", s.id, s.name));
        }
        files.sort();
        files
    }

    pub async fn read_local_file(&self, key: &str) -> Option<(String, String)> {
        if let Some(rest) = key.strip_prefix("workspace:") {
            let parts: Vec<&str> = rest.splitn(2, '/').collect();
            if parts.len() == 2 {
                let p = self
                    .data_dir
                    .join("workspaces")
                    .join(sanitize_filename(parts[0]))
                    .join(sanitize_filename(parts[1]));
                let content = tokio::fs::read_to_string(p).await.ok()?;
                return Some((parts[1].to_string(), content));
            }
        }
        if let Some(rest) = key.strip_prefix("skill:") {
            let p = self.data_dir.join("skills").join(sanitize_filename(rest));
            let content = tokio::fs::read_to_string(p).await.ok()?;
            return Some((rest.to_string(), content));
        }
        None
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        "file.txt".to_string()
    } else {
        trimmed.to_string()
    }
}
