# The ytm dev command. Load from ~/.bashrc:  [ -f "$HOME/projects/ytm/ytm.sh" ] && . "$HOME/projects/ytm/ytm.sh"
# Run "ytm help".
YTM_HOME="${YTM_HOME:-$HOME/projects/ytm}"
YTM_TARGET=x86_64-pc-windows-msvc
YTM_REPO=ethanoeyna/ytm
# Your copy: its own name, no update endpoints (it updates with ytm install). The public build signs updates.
YTM_PERSONAL='{"productName":"YouTube Music","plugins":{"updater":{"endpoints":[]}}}'
YTM_PUBLIC='{"bundle":{"createUpdaterArtifacts":true}}'

_ytm_docker() {
  docker info >/dev/null 2>&1 && return
  local exe="/mnt/c/Program Files/Docker/Docker/Docker Desktop.exe" i
  [ -f "$exe" ] || { echo "Docker isn't running. Start Docker Desktop on Windows first." >&2; return 1; }
  echo "Starting Docker Desktop..."
  "$exe" >/dev/null 2>&1 &
  for i in $(seq 120); do docker info >/dev/null 2>&1 && return; sleep 1; done
  echo "Docker Desktop didn't start within 2 min. Open it on Windows and check for errors." >&2; return 1
}

# Runs a command in the build container as you, so everything it writes is yours.
_ytm_in() {
  _ytm_docker || return
  (cd "$YTM_HOME" && mkdir -p .cache &&
    YTM_UID=$(id -u) YTM_GID=$(id -g) docker compose run --rm --quiet-pull "${YTM_ENV[@]}" build "$@")
}

# --public builds the release name (YTM); otherwise your own copy is named YouTube Music.
_ytm_name() {
  if [[ " $* " == *" --public "* ]]; then
    YTM_PRODUCT=YTM
    YTM_ENV=(-e "TAURI_CONFIG=$YTM_PUBLIC" -e TAURI_SIGNING_PRIVATE_KEY=/src/keys/updater.key
      -e TAURI_SIGNING_PRIVATE_KEY_PASSWORD=)
  else
    YTM_PRODUCT="YouTube Music"
    YTM_ENV=(-e "TAURI_CONFIG=$YTM_PERSONAL")
  fi
}

_ytm_windows_dir() { wslpath "$(cd /mnt/c && cmd.exe /c echo "%$1%" | tr -d '\r')"; }

# The NSIS installer into dist/. The CLI takes the name as --config (cargo builds read TAURI_CONFIG instead).
_ytm_package() {
  _ytm_name "$@"
  rm -rf "$YTM_HOME/target/$YTM_TARGET/release/bundle/nsis"
  _ytm_in sh -c "cargo tauri build --runner cargo-xwin --target $YTM_TARGET --bundles nsis \${TAURI_CONFIG:+--config \"\$TAURI_CONFIG\"}" || return
  mkdir -p "$YTM_HOME/dist" && cp "$YTM_HOME/target/$YTM_TARGET/release/bundle/nsis/"*-setup.exe "$YTM_HOME/dist/" &&
    ls -t "$YTM_HOME/dist/"*-setup.exe | head -n1
}

# The public installer and the latest.json its copies check for updates, published as GitHub release v<version>
# (gh is the GitHub CLI installed on Windows).
_ytm_release() {
  local version dir setup
  version=$(grep -m1 '"version"' "$YTM_HOME/app/tauri.conf.json" | cut -d'"' -f4)
  [ -z "$(git -C "$YTM_HOME" status --porcelain)" ] || { echo "Commit first: a release is what's committed." >&2; return 1; }
  gh.exe release view "v$version" -R "$YTM_REPO" >/dev/null 2>&1 &&
    { echo "v$version is out already: raise the version in app/tauri.conf.json and app/Cargo.toml." >&2; return 1; }
  _ytm_package --public || return
  dir="$YTM_HOME/target/$YTM_TARGET/release/bundle/nsis" setup="YTM_${version}_x64-setup.exe"
  [ -f "$dir/$setup.sig" ] || { echo "No update signature: is keys/updater.key there?" >&2; return 1; }
  printf '{\n  "version": "%s",\n  "pub_date": "%s",\n  "platforms": {\n    "windows-x86_64": {\n      "signature": "%s",\n      "url": "%s"\n    }\n  }\n}\n' \
    "$version" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$(cat "$dir/$setup.sig")" \
    "https://github.com/$YTM_REPO/releases/download/v$version/$setup" > "$dir/latest.json"
  git -C "$YTM_HOME" push -q &&
    gh.exe release create "v$version" -R "$YTM_REPO" --target main --title "YTM $version" --generate-notes \
      "$(wslpath -w "$dir/$setup")" "$(wslpath -w "$dir/latest.json")" | tr -d '\r'
}

_ytm_size() {
  local d
  for d in target .cache dist; do printf '  %-8s %s\n' "$d" "$(du -sh "$YTM_HOME/$d" 2>/dev/null | cut -f1)"; done
  printf '  %-8s %s\n' image "$(docker image ls --format '{{.Size}}' ytm-build 2>/dev/null | head -n1)"
}

ytm() {
  local cmd="$1" exe YTM_ENV=() YTM_PRODUCT
  shift 2>/dev/null
  case "$cmd" in
    run)
      _ytm_name "$@"
      _ytm_in cargo xwin build --target "$YTM_TARGET" || return
      exe="$YTM_HOME/target/$YTM_TARGET/debug/ytm.exe"
      # A running copy would only be woken (one copy at a time), so the new build replaces it.
      taskkill.exe /IM ytm.exe /F >/dev/null 2>&1
      echo "Running $(basename "$exe") (Ctrl+C to quit)"
      "$exe" ;;
    build)
      _ytm_name "$@"
      _ytm_in cargo xwin build --release --target "$YTM_TARGET" || return
      ls -lh "$YTM_HOME/target/$YTM_TARGET/release/ytm.exe" | awk '{print $5, $9}' ;;
    package) _ytm_package "$@" ;;
    release) _ytm_release ;;
    install)
      local setup tmp
      _ytm_package "$@" || return
      setup=$(ls -t "$YTM_HOME/dist/"*-setup.exe | head -n1)
      tmp="$(_ytm_windows_dir TEMP)/ytm-setup.exe"
      cp "$setup" "$tmp" && "$tmp" /S && rm -f "$tmp" || return
      # A silent install always adds a Desktop shortcut (its no-shortcut flag also skips the Start Menu one).
      powershell.exe -NoProfile -Command "Remove-Item -ErrorAction SilentlyContinue (Join-Path ([Environment]::GetFolderPath('Desktop')) '$YTM_PRODUCT.lnk')"
      echo "Installed $(basename "$setup"). Opening it; from now on it's in the Start Menu."
      # Explorer starts it, so the app doesn't keep this terminal's output open.
      explorer.exe "$(wslpath -w "$(_ytm_windows_dir LOCALAPPDATA)/$YTM_PRODUCT/ytm.exe")"; true ;;
    uninstall)
      _ytm_name "$@"
      local flags=/S
      [[ " $* " == *" --data "* ]] && flags="/S /DELETEAPPDATA"
      powershell.exe -NoProfile -Command "
        \$u = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' |
          Where-Object DisplayName -eq '$YTM_PRODUCT').UninstallString
        if (-not \$u) { 'Not installed: $YTM_PRODUCT'; exit 1 }
        Start-Process -Wait -FilePath \$u.Trim('\"') -ArgumentList '$flags'
        'Uninstalled $YTM_PRODUCT'" | tr -d '\r' ;;
    test)
      _ytm_in sh -c "cargo fmt --check && cargo xwin clippy --target $YTM_TARGET -- -D warnings" ;;
    stats) powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w "$YTM_HOME/tools/stats.ps1")" ;;
    icon) _ytm_in sh -c "cargo tauri icon icons/icon.svg -o icons && cd icons && rm -rf android ios Square*.png StoreLogo.png icon.icns 64x64.png" ;;
    shell) _ytm_in bash ;;
    image) _ytm_docker && (cd "$YTM_HOME" && docker compose build "$@") ;;
    size) _ytm_size ;;
    clean) rm -rf "$YTM_HOME/target" "$YTM_HOME/dist"; echo "Cleaned."; _ytm_size ;;
    remove)
      _ytm_docker && docker image rm ytm-build
      rm -rf "$YTM_HOME/target" "$YTM_HOME/.cache" "$YTM_HOME/dist"
      echo "Removed the build image and caches. Delete the ~/.bashrc line and this folder to remove the rest." ;;
    cd) cd "$YTM_HOME" || return ;;
    help|-h|--help|"")
      cat <<'EOF'
ytm <command>
  run [--public]       build and open the dev app (console logs, devtools)
  build [--public]     release ytm.exe
  package [--public]   the installer, into dist/
  release              publish the public installer and its update on GitHub (commit first)
  install [--public]   build the installer, install it on Windows and open the app
  uninstall [--public] [--data]   remove it (--data: also your login and cache)
  test                 format and lint checks
  stats                memory and CPU of ytm and Firefox, side by side
  icon                 regenerate app icons from app/icons/icon.svg
  shell                a shell in the build container
  image                rebuild the build image
  size                 disk use (target, caches, installers, image)
  clean                delete build output (target/, dist/)
  remove               delete the build image and every cache
  cd                   go to this folder
--public names the app YTM (the release name); without it your copy is YouTube Music.
EOF
      ;;
    *) echo "ytm: unknown command \"$cmd\" (ytm help)" >&2; return 1 ;;
  esac
}

_ytm_complete() {
  [ "$COMP_CWORD" -eq 1 ] && COMPREPLY=($(compgen -W "run build package release install uninstall test stats icon shell image size clean remove cd help" -- "${COMP_WORDS[1]}"))
}
complete -F _ytm_complete ytm
