use std::path::PathBuf;

use zelazo::{
    app::App,
    protocol::Server,
    shell::{
        WindowOptions,
        cli::{self, CliError, Common, Mode},
        run_app,
    },
    test::Harness,
    video::Videos,
};

use crate::{Menu, Msg, Viewer, WINDOW, look};

pub const USAGE: &str = "usage:
  dcmki_viewer_zelazo [PATH] [--gui] [--stdio | --control SOCKET] [--window WxH]
    the viewer; PATH is a DICOM or PDF file, or a directory to scan
  dcmki_viewer_zelazo [PATH] --png FILE [--screen NAME] [--window WxH]
    one picture; --screen is file (default), directory, about, search, tags_hidden or menu
  dcmki_viewer_zelazo [PATH] --stdio | --mcp    control protocol on stdin and stdout
  dcmki_viewer_zelazo [PATH] --explore SEED [--explore-steps N]    the explorer without a window";

zelazo::ir::named_enum! {
    enum Flag: "option" {
        Screen => "--screen",
    }
}

zelazo::ir::named_enum! {
    /// The states `--screen` takes, over the file or directory given.
    enum Pose: "screen" {
        File => "file",
        Directory => "directory",
        About => "about",
        Search => "search",
        TagsHidden => "tags_hidden",
        Menu => "menu",
    }
}

/// What a search box holds in the `search` screen.
const SEARCH_QUERY: &str = "patient";
const MENU_AT: (f32, f32) = (1400.0, 300.0);
/// The tag the menu of the `menu` screen belongs to.
const MENU_TAG: i32 = 5;

#[derive(Default)]
struct Options {
    common: Common,
    path: Option<PathBuf>,
    pose: Option<Pose>,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, CliError> {
    let mut args = args.into_iter();
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        if options.common.take(&arg, &mut args)? {
            continue;
        }
        if !arg.starts_with("--") {
            options.path = Some(PathBuf::from(arg));
            continue;
        }
        match cli::own::<Flag>(&arg)? {
            Flag::Screen => options.pose = Some(cli::parsed(&arg, &mut args)?),
        }
    }
    Ok(options)
}

fn still(path: Option<&PathBuf>, pose: Pose, videos: Videos) -> Viewer {
    let mut app = Viewer::new(videos);
    if let Some(path) = path {
        app.open_blocking(path);
    }
    match pose {
        Pose::File => {}
        Pose::Directory => app.show_files = true,
        Pose::About => app.show_about = true,
        Pose::Search => drop(app.update(Msg::SearchTags(SEARCH_QUERY.to_owned()))),
        Pose::TagsHidden => app.show_tags = false,
        Pose::Menu => {
            app.menu = Some(Menu::Tag {
                source_index: MENU_TAG,
                at: MENU_AT,
            });
        }
    }
    app
}

pub fn harness(app: Viewer, size: (u32, u32)) -> Harness<Viewer> {
    let videos = app.videos.clone();
    Harness::new(app)
        .size(size.0, size.1)
        .theme(look::theme())
        .assets(look::assets())
        .videos(videos)
}

/// Runs the command line; the result is what to print, empty when stdout carried the protocol.
pub fn run(args: impl IntoIterator<Item = String>) -> Result<String, CliError> {
    run_parsed(args).map_err(|error| error.with_usage(USAGE))
}

fn run_parsed(args: impl IntoIterator<Item = String>) -> Result<String, CliError> {
    let options = parse(args)?;
    if options.common.help {
        return Ok(USAGE.to_owned());
    }
    let size = options.common.size.unwrap_or(WINDOW);
    let mode = options.common.mode()?;
    if let Mode::Window { control, debug_overlay } = mode {
        let window = WindowOptions {
            title: format!("DICOM Viewer (zelazo) {}", crate::VERSION),
            control,
            debug_overlay,
            ..options.common.window_options()
        };
        let videos = Videos::new();
        let app = Viewer::new(videos.clone());
        let path = options.path;
        run_app(app, window, move |harness| {
            let mut harness = harness
                .size(size.0, size.1)
                .theme(look::theme())
                .assets(look::assets())
                .videos(videos);
            if let Some(path) = path {
                harness.send(Msg::OpenPath(path));
            }
            Server::new(harness)
        })?;
        return Ok(String::new());
    }
    let pose = options.pose.unwrap_or(Pose::File);
    let path = options.path;
    let start = move || harness(still(path.as_ref(), pose, Videos::new()), size);
    match mode {
        Mode::Serve(how) => cli::serve(Server::new(start()), how).map(|()| String::new()),
        Mode::Picture(file) => cli::picture(start(), &file),
        Mode::Film(request) => cli::film_plain(start, &request),
        Mode::Explore(request) => cli::explore_shrinking(start, &request, cli::Data::Mock),
        Mode::Window { .. } => Err(CliError::Usage("choose --png FILE or one of --stdio, --mcp".to_owned())),
    }
}
