use super::{
    App, AppError, CapturingStore, Cli, FileProfileStore, FixedPassword, OutputFormat, Parser,
};
use serde_json::Value;

pub(crate) type LiveApp = App<CapturingStore, FixedPassword, FileProfileStore>;

pub(crate) async fn run(app: &LiveApp, server: &str, args: &[&str]) -> Result<Value, AppError> {
    let mut argv = vec!["wekan", "--server", server, "--output", "json"];
    argv.extend_from_slice(args);
    let command = parse(app.credential_store(), server, &argv).await.command;
    let result = app.execute(command).await?;
    let human = wekan_cli::output::render_success(OutputFormat::Human, &result);
    assert!(!human.is_empty());
    Ok(
        serde_json::from_str::<Value>(&wekan_cli::output::render_success(
            OutputFormat::Json,
            &result,
        ))
        .unwrap()["data"]
            .clone(),
    )
}

/// Supply a fresh revision for lifecycle steps that are not testing concurrency.
/// Tests of stale edits pass their own --revision unchanged.
pub(crate) async fn parse(store: &CapturingStore, server: &str, argv: &[&str]) -> Cli {
    use clap::CommandFactory;
    let selection = argv.windows(2).find_map(|pair| match pair {
        ["board", "rename"] => Some(("board", "board_id")),
        ["board", "view-settings"] if argv.contains(&"update") => Some(("board", "board_id")),
        ["card", "update" | "set-custom-field"] => Some(("card", "card_id")),
        ["list", "update"] => Some(("list", "list_id")),
        ["swimlane", "update"] => Some(("swimlane", "swimlane_id")),
        _ => None,
    });
    let Some((family, id)) = selection.filter(|_| !argv.contains(&"--revision")) else {
        return Cli::try_parse_from(argv).unwrap();
    };
    let mut args = argv.to_vec();
    args.extend(["--revision", "1"]);
    let matches = Cli::command().try_get_matches_from(&args).unwrap();
    let mut target = &matches;
    while let Some((_, nested)) = target.subcommand() {
        target = nested;
    }
    let get = |key| target.get_one::<String>(key).unwrap();
    let board = get("board_id");
    let endpoint = match family {
        "board" => format!("boards/{board}"),
        "card" => format!("cards/{}", get(id)),
        _ => format!("boards/{board}/{family}s/{}", get(id)),
    };
    let token = store.credential.lock().unwrap().as_ref().unwrap().3.clone();
    let response = reqwest::Client::new()
        .get(format!("{server}/api/{endpoint}"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    // A missing or inaccessible target has no current revision. The write must
    // still reach Wekan so the test can verify its native 403/404 response.
    let document: Value = match response.status().as_u16() {
        403 | 404 => serde_json::json!({"revision":"1"}),
        _ => response.error_for_status().unwrap().json().await.unwrap(),
    };
    *args.last_mut().unwrap() = document["revision"].as_str().unwrap();
    Cli::try_parse_from(args).unwrap()
}
