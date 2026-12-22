# Snapfit: build and install the preferences app.
# Installs for the current user (no sudo) unless prefix is changed,
# e.g. `sudo just prefix=/usr install`.

app-id := 'io.github.eduardafa.Snapfit'
prefix := env_var('HOME') / '.local'

bin-dst := prefix / 'bin' / 'snapfit'
desktop-dst := prefix / 'share' / 'applications' / app-id + '.desktop'
icon-dst := prefix / 'share' / 'icons' / 'hicolor' / 'scalable' / 'apps' / app-id + '.svg'

applet-id := app-id + 'Applet'
applet-bin-dst := prefix / 'bin' / 'snapfit-applet'
applet-desktop-dst := prefix / 'share' / 'applications' / applet-id + '.desktop'
symbolic-icon-dst := prefix / 'share' / 'icons' / 'hicolor' / 'scalable' / 'apps' / app-id + '-symbolic.svg'

default: build-release

build-release:
    cargo build --release

# Build, then install the app and the panel applet, with launcher entries and icons
install: build-release
    install -Dm0755 target/release/snapfit {{bin-dst}}
    install -Dm0644 resources/icons/hicolor/scalable/apps/{{app-id}}.svg {{icon-dst}}
    install -Dm0644 resources/{{app-id}}.desktop {{desktop-dst}}
    sed -i 's|^Exec=snapfit$|Exec={{bin-dst}}|' {{desktop-dst}}
    install -Dm0755 target/release/snapfit-applet {{applet-bin-dst}}
    install -Dm0644 resources/icons/hicolor/scalable/apps/{{app-id}}-symbolic.svg {{symbolic-icon-dst}}
    install -Dm0644 resources/{{applet-id}}.desktop {{applet-desktop-dst}}
    sed -i 's|^Exec=snapfit-applet$|Exec={{applet-bin-dst}}|' {{applet-desktop-dst}}
    -update-desktop-database {{prefix}}/share/applications 2>/dev/null
    -gtk-update-icon-cache -q -t {{prefix}}/share/icons/hicolor 2>/dev/null

uninstall:
    rm -f {{bin-dst}} {{desktop-dst}} {{icon-dst}}
    rm -f {{applet-bin-dst}} {{applet-desktop-dst}} {{symbolic-icon-dst}}

# Retake the README screenshots (opens Snapfit for a few seconds, shows the defaults)
screenshots:
    cargo build
    SNAPFIT_SCREENSHOT_DIR=docs/images ./target/debug/snapfit
