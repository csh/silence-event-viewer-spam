# silence-event-viewer-spam

## Why?

I recently found myself in a situation where an Unreal Engine game server was blowing up Event Viewer, discovering some 40k entries which were already written to a log file.

I attempted to find a way to disable this behaviour but couldn't, so now this exists.

## Usage

I used [Ultimate-ASI-Loader] to load the DLL, but you can use whatever DLL sideloader you're comfortable with.

1. Install [Ultimate-ASI-Loader]
2. Build the project (requires Rust nightly)
3. Copy the silence-event-viewer-spam.dll to `<executable directory>\plugins` and rename to `silence-event-viewer-spam.asi`

[Ultimate-ASI-Loader]: https://github.com/ThirteenAG/Ultimate-ASI-Loader