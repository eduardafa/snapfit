# Cosmic Snap: build and install the preferences app.
# Installs for the current user (no sudo) unless prefix is changed,
# e.g. `sudo just prefix=/usr install`.

app-id := 'io.github.eduardafa.CosmicSnap'
prefix := env_var('HOME') / '.local'

bin-dst := prefix / 'bin' / 'cosmic-snap'
desktop-dst := prefix / 'share' / 'applications' / app-id + '.desktop'
icon-dst := prefix / 'share' / 'icons' / 'hicolor' / 'scalable' / 'apps' / app-id + '.svg'

default: build-release

build-release:
    cargo build --release

# Build, then install the app, its launcher entry and icon
install: build-release
    install -Dm0755 target/release/cosmic-snap {{bin-dst}}
    install -Dm0644 resources/icons/hicolor/scalable/apps/{{app-id}}.svg {{icon-dst}}
    install -Dm0644 resources/{{app-id}}.desktop {{desktop-dst}}
    sed -i 's|^Exec=cosmic-snap$|Exec={{bin-dst}}|' {{desktop-dst}}
    -update-desktop-database {{prefix}}/share/applications 2>/dev/null
    -gtk-update-icon-cache -q -t {{prefix}}/share/icons/hicolor 2>/dev/null

uninstall:
    rm -f {{bin-dst}} {{desktop-dst}} {{icon-dst}}
