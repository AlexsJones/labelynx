mod ai;
mod prompt;
use crate::ai::AI;
use clap::Parser;
use log::debug;
use octocrab::models::Label;
use octocrab::models::issues::Issue;
use octocrab::{models, params, Octocrab};
use std::collections::BTreeSet;

#[derive(Parser)]
struct Args {
    /// Github Organization/Repository slug e.g., AlexsJones/labelynx
    #[clap(short, long, required = true)]
    repository: String,
    #[clap(short, long, required = false)]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let args = Args::parse();
    let token = std::env::var("GITHUB_TOKEN").expect("GITHUB_TOKEN env variable is required");
    let octocrab = Octocrab::builder().personal_token(token).build()?;
    // split the string into org and repo
    let s = args.repository.split("/").collect::<Vec<&str>>();
    if s.len() < 2 {
        println!("Please submit this format of --repository organization/repository");
    }
    let mut page = octocrab
        .issues(s[0], s[1])
        .list()
        // Optional Parameters
        .state(params::State::Open)
        .per_page(50)
        .send()
        .await?;

    let mut issues: Vec<Issue> = vec![];
    let mut labels: Vec<Vec<Label>> = vec![];
    loop {
        for issue in page.clone() {
            debug!("{}", issue.title);
            labels.push(issue.clone().labels);
            issues.push(issue);
        }
        page = match octocrab
            .get_page::<models::issues::Issue>(&page.next)
            .await?
        {
            Some(next_page) => next_page,
            None => break,
        }
    }
    // deduplicate
    let unique_labels: BTreeSet<String> = labels
        .into_iter()
        .flatten()
        .filter_map(|l| Some(l.name)) // Label.name is Option<String>
        // .map(|s| s.to_lowercase())    // <- optional: normalize to avoid case dupes
        .collect();

    // convert unique labels to a string
    let issuel = unique_labels.iter().cloned().collect::<Vec<_>>().join(", ");
    debug!("unique labels: {unique_labels:?}");

    let openai_provider = ai::openai::OpenAIProvider::new();
    // filter issues only for ones that have a body
    let issues_with_body = issues
        .iter()
        .filter(|x| x.body.as_ref().is_some_and(|b| !b.trim().is_empty()))
        .collect::<Vec<&Issue>>();

    // build the prompt
    for issue in issues_with_body {
        let issue = issue.clone();
        let prompt = format!(
            "{} {} {}",
            prompt::default_prompt,
            issuel,
            issue.body.unwrap()
        );

        let response = openai_provider.get_completion(prompt).unwrap();
        let new_labels_vec: Vec<String> =
            response.split(',').map(|s| s.trim().to_string()).collect();
        println!(
            "Issue {} has been assigned {} labels",
            issue.number,
            new_labels_vec.join(",")
        );
        if !args.dry_run {
            let issue = octocrab
                .issues(s[0], s[1])
                .update(issue.number)
                // Optional Parameters
                .labels(&new_labels_vec)
                // Send the request
                .send()
                .await?;
        }
    }

    Ok(())
}
