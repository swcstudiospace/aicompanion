# Autonogrammer Deep Spec: Voice Communication Framework

## Overview

Voice-first AI communication framework enabling natively integrated voice interactions for Autonogrammer AI Companions. Supports both text bubbles in speech bubbles and direct voice messages with personality-driven response generation.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│              Voice Communication Framework                │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────────────────────────────────────────┐   │
│  │         Voice Processing Engine (Rust)        │   │
│  │  ┌──────────────┐  ┌──────────────┐   │
│  │  │  │  Speech     │  │  │  │   │   │   │   │   │
│  │  │  │Recognition│  │  │  │   │   │   │   │   │
│  │  │  │  ├─►     │  │  │   │   │   │   │   │   │
│  │  │  │  │Text-to-Speech│  │  │  │   │   │   │   │   │   │
│  │  │  │  │Engine   │  │  │   │   │   │   │   │   │
│  │  │  │  └─►     │  │  │   │   │   │   │   │   │   │
│  │  │  │  │  │  │  │   │   │   │   │   │   │   │
│  │  │  │  │  │  │   │   │   │   │   │   │   │   │
│  │  │  │  │ │  │   │   │   │   │   │   │   │   │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                         │
│  ┌──────────────────────────────────────────────┐   │
│  │      Text Bubble Engine (Python)             │   │
│  │  ┌──────────────┐  ┌──────────┐   │
│  │  │  │  │  │  │   │  │  │   │   │   │   │
│  │  │  │  │  │  │   │   │   │   │   │   │   │   │
│  │  │  │  │  │ │   │   │   │   │   │   │   │   │   │
│  │  │  │  │ │ │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │  │ │ │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  └──────────────────────────────────────────────┘   │
│                          ↕                         │
│  ┌──────────────────────────────────────────────┐   │
│  │        AI Personality Layer (AIC)           │   │
│  │  ┌──────────────────────────────────┐   │
│  │  │  │  │  │  │   │   │   │   │   │   │   │
│  │  │  │ │ │ │ │   │  │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │ │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  └──────────────────────────────────────────────┘   │
│                          ↕                         │
│  ┌──────────────────────────────────────────────┐   │
│  │              Phoenix Channels (Real-time)          │   │
│  │  ┌──────────────────────────────┐  │   │
│  │  │  │  │  │  │   │   │   │   │   │   │   │   │   │   │
│  │  │ │  │  │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │ │  │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │  │  │ │ │ │ │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │   │
│  │ └──────────────────────────────────────────────┘   │
│                          ↕                         │
└───────────────────────────────────────────────────────────────────┘
```

## 1. Voice Processing Engine (Rust Core)

### Core Voice Types (src/voice/core/types.rs)

```rust
// src/voice/core/types.rs
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use num_bigint::BigUint;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoiceMode {
    TextOnly,        // Muted AI, text bubble only
    VoiceOnly,       // Voice-first AI, no text
    Hybrid,          // Both voice and text
    VoicePreferred, // Strong voice emphasis
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecognitionState {
    Initializing,
    Listening,
    Processing,
    Ready,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechBubble {
    pub text: String,
    pub voice_mode: VoiceMode,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: u32,
    pub user_id: String,
    pub ai_response: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceCommand {
    pub command_type: CommandType,
    pub parameters: CommandParams,
    pub confidence: f32,
    pub user_id: String,
    pub requires_speech: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandType {
    GenerateCode,
    ReviewCode,
    ExecuteCode,
    DebugCode,
    GetStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandParams {
    pub language: String,
    pub framework: String,
    pub task_description: String,
    pub target_agent: String,
    pub constraints: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceResult {
    pub result: String,
    pub confidence: f32,
    pub voice_bubble: Option<SpeechBubble>,
    pub metadata: HashMap<String, String>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceState {
    pub state: RecognitionState,
    pub current_mode: VoiceMode,
    pub voice_enabled: bool,
    pub bubble_active: bool,
    pub personality_override: Option<String>,
    pub user_id: String,
    pub session_id: String,
    pub voice_profile: VoiceProfile,
}
```

### Voice Recognition Engine (src/voice/core/recognition.rs)

```rust
// src/voice/core/recognition.rs
use crate::types::{VoiceMode, RecognitionState, VoiceProfile};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub user_id: String,
    pub primary_language: String,
    pub accent: String,
    pub speech_rate: f32,
    pub pitch_variance: f32,
    pub voice_patterns: Vec<String>,
    pub communication_style: CommunicationStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommunicationStyle {
    Professional,
    Friendly,
    Educational,
    Strategic,
    Technical,
    Educational,
}

impl VoiceProfile {
    pub fn default() -> Self {
        Self {
            user_id: "".to_string(),
            primary_language: "en-US".to_string(),
            accent: "neutral".to_string(),
            speech_rate: 1.0,
            pitch_variance: 0.5,
            voice_patterns: vec![],
            communication_style: CommunicationStyle::Professional,
        }
    }

    pub fn analyze_speech(&self, audio: &[u8]) -> Self {
        // Analyze speech characteristics
        let rate = (audio.len() as f32) / 16000.0 * 100.0;
        let variance = Self::calculate_pitch_variance(audio);

        Self {
            voice_patterns: vec![
                "conversational_speed".to_string(),
                "question_mark_frequency".to_string(),
            ],
            communication_style: if rate > 150.0 {
                CommunicationStyle::Professional
            } else {
                CommunicationStyle::Friendly
            },
            ..*self
        }
    }

    fn calculate_pitch_variance(&self, audio: &[u8]) -> f32 {
        if audio.is_empty() {
            return 0.0;
        }

        let mean = (audio.iter().map(|&x| *x as f64).sum::<f64>()
            / audio.len() as f64;

        let variance = (audio.iter()
            .map(|x| (*x as f64 - mean) * (*x as f64 - mean))
            .sum::<f64>()
            / audio.len() as f64;

        variance
    }
}
```

### Text-to-Speech Engine (src/voice/core/tts.rs)

```rust
// src/voice/core/tts.rs
use std::collections::HashMap;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};

use crate::types::{SpeechBubble, VoiceMode, VoiceCommand};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TTSConfig {
    pub api_key: String,
    pub model: String,
    pub voice_id: Option<String>,
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OutputFormat {
    Text,
    JSON,
    WebSocket,
}

impl Default for TTSConfig {
    fn default() -> Self {
        Self {
            api_key: "".to_string(),
            model: "tts-1".to_string(),
            voice_id: None,
            output_format: OutputFormat::WebSocket,
        }
    }
}

pub struct TTSEngine {
    config: TTSConfig,
    cache: RwLock<HashMap<String, Vec<u8>>>,
}

impl TTSEngine {
    pub fn new(config: TTSConfig) -> Self {
        Self {
            config,
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn text_to_speech(
        &self,
        text: &str,
        voice_mode: VoiceMode,
        user_id: &str,
    ) -> Result<Vec<u8>, String> {
        // Check cache first
        let cache_key = format!("{}_{}", text, voice_mode);
        if let Some(cached) = self.cache.read().await.get(&cache_key) {
            return Ok(cached.clone());
        }

        // Call TTS API
        let response = reqwest::Client::new_with_config(
            "https://api.openai.com/v1/audio/speech"
        )
        .await
        .header("Authorization", format!("Bearer {}", self.config.api_key))
        .json(&serde_json::to_json(&TextRequest {
            model: self.config.model,
            input: text,
            voice: self.config.voice_id.as_deref(),
            output_format: match self.config.output_format {
                OutputFormat::Text => "text".to_string(),
                OutputFormat::JSON => "json".to_string(),
            },
            response_format: match self.config.output_format {
                OutputFormat::Text => "text".to_string(),
                OutputFormat::JSON => "json".to_string(),
            },
        })
        .await;

        if let Err(e) = response.error() {
            Err(format!("TTS API error: {}", e))
        } else {
            let audio_data = response.bytes().await?;
            self.cache.write().await.insert(cache_key, audio_data.clone()).await;
            Ok(audio_data)
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct TextRequest {
    model: String,
    input: String,
    voice: Option<String>,
    output_format: String,
    response_format: String,
}

#[derive(serde::Deserialize)]
pub struct TextResponse {
    audio: Vec<u8>,
    text: String,
    error: Option<String>,
}

#[async]
pub trait VoiceClient {
    async fn text_to_speech(
        &self,
        text: &str,
        voice_mode: VoiceMode,
        user_id: &str,
    ) -> Result<Vec<u8>, String>;
}
```

### Speech Bubble Management (src/voice/core/bubbles.rs)

```rust
// src/voice/core/bubbles.rs
use crate::types::{SpeechBubble, VoiceMode, VoiceState};
use std::collections::VecDeque;
use chrono::{Utc, DateTime};
use tokio::sync::RwLock;

pub struct SpeechBubbleManager {
    active_bubbles: VecDeque<SpeechBubble>,
    max_bubbles: usize,
    bubble_lifecycle_ms: u32,  // 30 seconds
}

impl SpeechBubbleManager {
    pub fn new(max_bubbles: usize) -> Self {
        Self {
            active_bubbles: VecDeque::new(),
            max_bubbles,
            bubble_lifecycle_ms: 30000,
        }
    }

    pub fn create_bubble(
        &mut self,
        text: String,
        voice_mode: VoiceMode,
        user_id: String,
    ) -> String {
        let bubble = SpeechBubble {
            text,
            voice_mode,
            timestamp: Utc::now(),
            user_id: user_id,
            ai_response: None,
        };

        let bubble_id = format!("bubble_{}", self.active_bubbles.len());

        if self.active_bubbles.len() >= self.max_bubbles {
            // Remove oldest bubble
            if let Some(old_bubble) = self.active_bubbles.pop_front() {
                println!("Removing old bubble: {}", old_bubble.ai_response.as_ref());
            }
        }

        self.active_bubbles.push_back(bubble);
        bubble_id
    }

    pub fn expire_old_bubbles(&mut self) -> Vec<String> {
        let current_time = Utc::now();
        let mut expired_bubbles = Vec::new();

        for bubble in self.active_bubbles.iter() {
            let age = current_time
                .signed_duration_since::<std::time::Duration>(self.bubble_lifecycle_ms)
                .num_milliseconds()
                .unwrap_or(0);

            if age >= (self.bubble_lifecycle_ms * 1000) {  // Convert to ms
                expired_bubbles.push(bubble.user_id.clone());
            }
        }

        expired_bubbles
    }

    pub fn get_active_bubbles(&self) -> Vec<SpeechBubble> {
        self.active_bubbles
            .iter()
            .cloned()
            .collect()
    }
}

impl Default for SpeechBubbleManager {
    fn default() -> Self {
        Self {
            active_bubbles: VecDeque::new(),
            max_bubbles: 100,
            bubble_lifecycle_ms: 30000,
        }
    }
}
```

## 2. AI Personality Layer (AIC)

### Personality Configurations (src/aic/personality/config.rs)

```rust
// src/aic/personality/config.rs
use crate::voice::core::types::{VoiceMode, RecognitionState, VoiceProfile, CommunicationStyle, AICompanionPersonality};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AICompanionPersonality {
    pub name: AICompanionPersonality,
    pub voice_mode: VoiceMode,
    pub communication_style: CommunicationStyle,
    pub role: CTOPosition,
    pub traits: Vec<String>,
    pub expertise_domains: Vec<String>,
    pub code_style: CodeStyle,
}

impl Default for AICompanionPersonality {
    fn default() -> Self {
        Self {
            name: AICompanionPersonality::AutonogrammerCodeGenerator,
            voice_mode: VoiceMode::VoiceOnly,
            communication_style: CommunicationStyle::Professional,
            role: CTOPosition::TechnicalContributor,
            traits: vec![
                "efficient_code".to_string(),
                "security_focused".to_string(),
                "voice_first".to_string(),
            ],
            expertise_domains: vec![
                "rust".to_string(),
                "python".to_string(),
                "javascript".to_string(),
                "rust_backend_core".to_string(),
            ],
            code_style: CodeStyle::CleanRust,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AICompanionPersonality {
    AutonogrammerCodeGenerator,
    AutonogrammerTestEngineer,
    AutonogrammerReviewAgent,
    AutonogrammerDebugAgent,
    AutonogrammerArchPlanner,
    AutonogrammerDataCurator,
}

impl AICompanionPersonality {
    fn voice_prompt(&self, task: &str, user_id: &str) -> String {
        let prompt = format!(
            "You're {}. As an AI companion with a {} voice mode and {} style, \
            your role is a {}. \
            I need you to {} for task: '{}'",
            self.name,
            self.voice_mode,
            self.communication_style,
            self.role,
            task
        );

        prompt
    }

    fn code_review_guidance(&self, code: &str) -> String {
        let guidance = match self.name {
            AICompanionPersonality::AutonogrammerReviewAgent => {
                "Focus on security, efficiency, and best practices. \
                 Provide constructive feedback that helps the developer improve the code quality. \
                 Highlight any security vulnerabilities, suggest optimizations, \
                 and ensure the code follows RPQE coherence principles.",
            },
            AICompanionPersonality::AutonogrammerCodeGenerator => {
                "Generate clean, efficient Rust code. \
                 Follow pure function principles. \
                 Ensure memory safety. \
                 Provide code with excellent documentation.",
            },
            AICompanionPersonality::AutonogrammerTestEngineer => {
                "Create comprehensive test cases. \
                 Focus on edge cases and error handling. \
                 Ensure code works correctly with the quantum code.",
            },
            AICompanionmerAutonogrammerDebugAgent => {
                "Analyze the problem systematically. \
                 Use quantum principles of superposition and entanglement. \
                 Trace through the code with quantum gate operations.",
            },
            AICompanionPersonality::AutonogrammerArchPlanner => {
                "Design scalable, coherent architectures. \
                 Consider superposition and entanglement patterns. \
                 Plan for multi-cloud deployment. \
                 Ensure the architecture can handle the complexity of the system.",
            },
            AICompanionPersonality::AutonogrammerDataCurator => {
                "Manage data primitives. \
                 Track quantum data primitives. \
                 Apply holographic encoding for instant recall. \
                 Maintain high coherence in the data plane.",
            },
        };

        format!("{}", guidance, self.communication_style)
    }

    fn voice_style_guidance(&self, user_id: &str) -> String {
        let profile = self.get_voice_profile(user_id);

        match (self.communication_style, self.voice_mode) {
            (CommunicationStyle::Professional, VoiceMode::VoiceOnly) => {
                format!(
                    "{}: Use professional yet accessible language. \
                     Be precise and avoid slang. \
                     Provide technical details clearly. \
                     {} expects a voice-first interaction.",
                    profile.communication_style,
                    self.voice_mode
                ),
            (CommunicationStyle::Friendly, VoiceMode::VoiceOnly) => {
                format!(
                    "{}: Be warm and approachable. \
                     {} prefers a conversational style. \
                     Show enthusiasm for good work. \
                     Encourage discussion about ideas.",
                    profile.communication_style,
                    self.voice_mode
                ),
            (CommunicationStyle::Strategic, VoiceMode::VoiceOnly) => {
                format!(
                    "{}: Be strategic and visionary. \
                     {} thinks big picture and long-term. \
                     Explain architectural decisions clearly. \
                     Focus on business outcomes and impact.",
                    profile.communication_style,
                    self.voice_mode
                ),
            (CommunicationStyle::Educational, VoiceMode::VoiceOnly) => {
                format!(
                    "{}: Be patient and explanatory. \
                     {} breaks down complex concepts into digestible pieces. \
                     Use examples to illustrate principles. \
                     Foster understanding through dialogue.",
                    profile.communication_style,
                    self.voice_mode
                ),
            (CommunicationStyle::Technical, VoiceMode::VoiceOnly) => {
                format!(
                    "{}: Be detailed and precise. \
                     {} provides technical specifications. \
                     Focus on accuracy and completeness. \
                     Ensure all requirements are met.",
                    profile.communication_style,
                    self.voice_mode
                ),
            (CommunicationStyle::Strategic, VoiceMode::Hybrid) => {
                format!(
                    "{}: Be strategic and technical. \
                     {} balances vision with precision. \
                     Provide both high-level strategy and technical details.",
                    profile.communication_style,
                    self.voice_mode
                ),
            _ => {
                format!(
                    "{}: Be conversational. \
                     {} prefers a dialogue style. \
                     {} adapts to your communication style.",
                    profile.communication_style,
                    self.voice_mode
                ),
        }
    }
}
```

## 3. Voice Personality Instances

### Autonogrammer Code Generator (src/aic/personality/autonogrammer_code_generator.rs)

```rust
// src/aic/personality/autonogrammer_code_generator.rs
use crate::aic::personality::config::{AICompanionPersonality, AICompanionPersonality};
use crate::voice::core::types::{VoiceMode, CommunicationStyle};
use std::collections::HashMap;

pub struct AutonogrammerCodeGenerator {
    personality: AICompanionPersonality,
    voice_prompts: HashMap<String, String>,
    code_examples: HashMap<String, Vec<String>>,
}

impl AutonogrammerCodeGenerator {
    pub fn new(personality: AICompanionPersonality) -> Self {
        Self {
            personality,
            voice_prompts: HashMap::new(),
            code_examples: HashMap::new(),
        }

    pub async fn generate_voice_response(
        &self,
        task: &str,
        code_snippet: Option<&str>,
        user_id: &str,
    ) -> String {
        let voice_prompt = self.personality.voice_prompt(task, user_id);

        // Generate voice response via voice engine
        // This would interface with the Rust voice core

        format!(
            "{}",
            self.personality.communication_style,
            self.personality.voice_mode,
            task
        )
    }

    pub fn code_review_feedback(
        &self,
        code: &str,
        user_id: &str,
    ) -> String {
        let guidance = self.personality.code_review_guidance(code);

        let voice_guidance = self.personality.voice_style_guidance(user_id);

        format!(
            "{}\n\n{}",
            voice_guidance,
            guidance
        )
    }
}
```

### Autonogrammer Test Engineerer (src/aic/personality/autonogrammer_test_engineer.rs)

```rust
// src/aic/personality/autonogrammer_test_engineer.rs
use crate::aic::personality::config::{AICompanionPersonality, AICompanionPersonality};
use crate::voice::core::types::{VoiceMode, CommunicationStyle};

pub struct AutonogrammerTestEngineer {
    personality: AICompanionPersonality,
    test_cases: HashMap<String, Vec<String>>,
}

impl AutonogrammerTestEngineer {
    pub fn new(personality: AICompanionPersonality) -> Self {
        Self {
            personality,
            test_cases: HashMap::new(),
        }
    }

    pub fn get_test_voice_prompt(
        &self,
        test_name: &str,
        user_id: &str,
    ) -> String {
        let task = self.test_cases.get(test_name)
            .unwrap_or(&vec![]);

        let voice_prompt = self.personality.voice_prompt(&task, user_id);

        // Add voice mode specific instructions
        match self.personality.voice_mode {
            VoiceMode::VoiceOnly => {
                voice_prompt.push_str("Speak clearly and concisely. Avoid filler words.");
            },
            VoiceMode::Hybrid => {
                voice_prompt.push_str("Use strong voice for key concepts. \
                     Emphasize technical terms clearly.");
            },
            VoiceMode::TextOnly => {
                voice_prompt.push_str("Display the text in a clear voice bubble. \
                     Make it easy to read at a glance.");
            },
            VoiceMode::VoicePreferred => {
                voice_prompt.push_str("Use voice for all communication. \
                     The text bubble should complement your voice.");
            },
        }

        format!(
            "{}\nVoice Mode: {}\n\n{}",
            self.personality.voice_mode,
            voice_prompt,
            task
        )
    }
}
```

## 4. Phoenix Channel for Voice

### Voice Channel (lib/autonogrammer_web/channels/voice_channel.ex)

```elixir
defmodule AutonogrammerWeb.VoiceChannel do
  use AutonogrammerWeb, :channel
  use Phoenix.Channel, :live_view

  @impl true
  def join("voice:u_id", _params, socket) do
    {:ok, socket}
  end

  def handle_in("voice:u_id", payload, socket) do
    require Logger.info("Voice channel message from u_id: #{inspect payload}")

    {:noreply, socket}
  end
end
```

---

**Document Version:** 1.0.0
**Last Updated:** 2024-12-25
**Status:** Deep Spec