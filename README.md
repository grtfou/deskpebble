# DeskPebble

English | [繁體中文](README.zh-TW.md)

DeskPebble is a small tool that lives on your computer's desktop. It does only two things:

- **Calendar**: see the dates, and write down what you need to do on a day (these are called "events").
- **Sticky notes**: write reminders. You can change their color, make words **bold**, and add web addresses you can click.

The calendar and the notes stay on the desktop, so they never cover the windows you are using. You can drag them where you like and then lock them, so they won't get dragged away. DeskPebble uses very few computer resources, so it is fine to leave it running all the time.

It works on these computers:

- **macOS**: tested on Macs with Intel chips.
- **Windows 10**: the first version works; the newest features have not been tried there yet.

## Documentation

| I want to… | Read |
|---|---|
| Learn how to use DeskPebble | [User guide](docs/guide/using.md) |
| Build DeskPebble myself on a Mac | [Build on a Mac](docs/guide/build-mac.md) |
| Build DeskPebble myself on Windows 10 | [Build on Windows 10](docs/guide/build-windows.md) |
| Fully test DeskPebble on Windows 10 and report the results | [Windows test checklist](docs/windows-build.md) |
| Understand how the program is designed | [Project overview](doc/project.md) (short), [implementation plan](docs/implementation-plan.md) (every detail) |

"Building" means turning the code (text written for people to read) into a program the computer can run directly. DeskPebble has no ready-made installer to download, so follow the guides above to build it yourself.

## For developers

In the project folder, run:

```bash
npm ci                                  # install frontend packages
npm test                                # frontend tests
cd src-tauri && cargo test && cd ..     # Rust tests
npm run tauri build -- --bundles app    # macOS: build DeskPebble.app
npm run tauri build -- --bundles nsis   # Windows: build the installer
npm run tauri build -- --no-bundle      # Windows: only deskpebble.exe, to use without installing
```

Tech: Tauri 2 (Rust) + TypeScript + Vite, with no frontend framework.
