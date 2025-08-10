pub mod openai;

use std::error::Error;

pub trait AI {
    fn get_completion(&self, prompt: String) -> Result<String, Box<dyn Error>>;
}
