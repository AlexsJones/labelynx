# Labelynx

Labelynx is a powerful GitHub issue labeling assistant that uses AI to automatically analyze and apply relevant labels to issues. It helps maintain consistent labeling across your repositories, saving time and improving issue tracking.

## Features

- **AI-Powered Labeling**: Automatically suggests appropriate labels based on issue content
- **Flexible AI Backends**: Supports multiple AI providers through a plugin architecture
- **Dry Run Mode**: Test label suggestions before applying them
- **GitHub Integration**: Seamlessly works with any GitHub repository
- **Customizable Prompts**: Fine-tune the AI's behavior with custom prompts

## Supported AI Backends

Currently, Labelynx supports the following AI providers:

- **OpenAI** (GPT-3.5-turbo by default)
  - Requires `OPENAI_API_KEY` environment variable
  - Easily extensible to support other models

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/AlexsJones/labelynx.git
   cd labelynx
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

1. Set up your GitHub Personal Access Token with `repo` scope and export it:
   ```bash
   export GITHUB_TOKEN=your_github_token_here
   ```

2. For OpenAI, set your API key:
   ```bash
   export OPENAI_API_KEY=your_openai_api_key_here
   ```

3. Run Labelynx:
   ```bash
   cargo run -- --repository owner/repo
   ```

### Options

- `--repository` / `-r`: GitHub repository in format `owner/repo` (required)
- `--dry-run` / `-d`: Preview label suggestions without applying them (optional)

## Configuration

### Custom Prompts

You can modify the default prompt in `src/prompt/mod.rs` to better suit your needs. The default prompt is:

```
Given I have the following labels: '{}' help me identify the most appropriate to assign to the following issue, only reply with comma delimited labels only e.g., 'Good, Enhancement': {}
```

## Extending with New AI Providers

Labelynx is designed with extensibility in mind. To add a new AI provider:

1. Create a new module in `src/ai/`
2. Implement the `AI` trait for your provider
3. Update the main application to use your new provider

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- Built with Rust for performance and safety
- Uses the `octocrab` crate for GitHub API integration
- AI integration through OpenAI's API

## Docker

### Quick Start

```bash
docker build -t labelynx .
docker run \
  -e GITHUB_TOKEN=your_token \
  -e OPENAI_API_KEY=your_key \
  labelynx --repository owner/repo
```

### Docker Compose

For local development, use docker-compose:

```bash
export GITHUB_TOKEN=your_token
export OPENAI_API_KEY=your_key
export TARGET_REPOSITORY=owner/repo
docker compose up --build
```

### Pre-built Images

Pull the latest image from GitHub Container Registry:

```bash
docker pull ghcr.io/alexsjones/labelynx:latest
docker run \
  -e GITHUB_TOKEN=your_token \
  -e OPENAI_API_KEY=your_key \
  ghcr.io/alexsjones/labelynx:latest --repository owner/repo
```

### Dry Run Mode

```bash
docker run \
  -e GITHUB_TOKEN=your_token \
  -e OPENAI_API_KEY=your_key \
  labelynx --repository owner/repo --dry-run
```
