#!/usr/bin/env bash
# Compila el APK de depuración dentro de Docker: ./docker/apk.sh
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/musica-stats-android"
mkdir -p "$cache"/{home,cargo,target,node_modules,dist,datos-vacio} "$raiz"/ui/{node_modules,dist} "$raiz/datos"

docker build -t musica-stats-android -f "$raiz/docker/android.Dockerfile" "$raiz/docker"

# datos/ se tapa con una carpeta vacía: el historial nunca entra al contenedor.
docker run --rm --user "$(id -u):$(id -g)" \
  -v "$raiz":/app \
  -v "$cache/datos-vacio":/app/datos \
  -v "$cache/node_modules":/app/ui/node_modules \
  -v "$cache/dist":/app/ui/dist \
  -v "$cache/target":/cache/target \
  -v "$cache/cargo":/cache/cargo \
  -v "$cache/home":/cache/home \
  -e HOME=/cache/home \
  -e GRADLE_USER_HOME=/cache/home/.gradle \
  -e ANDROID_USER_HOME=/cache/home/.android \
  -e CARGO_HOME=/cache/cargo \
  -e CARGO_TARGET_DIR=/cache/target \
  -e CARGO_PROFILE_DEV_OPT_LEVEL=2 \
  musica-stats-android bash -c '
    set -euo pipefail
    cd ui
    npm ci
    [ -d ../src-tauri/gen/android ] || npm run tauri android init -- --ci --skip-targets-install
    npm run tauri android build -- --debug --apk --target aarch64
  '

find "$raiz/src-tauri/gen/android" -name '*.apk'
