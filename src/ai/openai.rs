use crate::ai::AI;
use openai_api_rust::chat::*;
use openai_api_rust::*;
use std::error::Error;

pub struct OpenAIProvider {
    open_ai: OpenAI,
    default_model: String,
}

impl AI for OpenAIProvider {
    fn get_completion(&self, prompt: String) -> Result<String, Box<dyn Error>> {
        let body = ChatBody {
            model: self.default_model.clone(),
            max_tokens: Some(120),
            temperature: Some(0_f32),
            top_p: Some(0_f32),
            n: Some(1),
            stream: Some(false),
            stop: None,
            presence_penalty: None,
            frequency_penalty: None,
            logit_bias: None,
            user: None,
            messages: vec![Message {
                role: Role::User,
                content: prompt,
            }],
        };
        let rs = self.open_ai.chat_completion_create(&body).unwrap();
        let choice = rs.choices.first().unwrap();
        let message = choice.message.as_ref().unwrap();
        let output = &message.content;
        Ok(String::from(output))
    }
}
impl OpenAIProvider {
    pub fn new() -> OpenAIProvider {
        let auth = Auth::from_env().unwrap();
        let open_ai = OpenAI::new(auth, "https://api.openai.com/v1/");
        OpenAIProvider {
            open_ai,
            default_model: "gpt-3.5-turbo".to_string(),
        }
    }
}
