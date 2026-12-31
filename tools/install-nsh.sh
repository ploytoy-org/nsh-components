#!/usr/bin/env bash
# 保留官方 CLI 相邻的 runtime 目录。下载摘要来自 v0.12.0 的 Release assets。
set -euo pipefail
case "$RUNNER_OS-$RUNNER_ARCH" in
  Linux-X64) file=nsh-linux-x86_64.tar.gz; sha=51bfac1ad4a0cda659142aa786fb90de2f141ef26c8c93571348c13a9a693cb0 ;;
  macOS-ARM64) file=nsh-macos-arm64.tar.gz; sha=630bf19f5a5c056029a3d6d87053ba3432773b0d5abc936663c8932dd75ed5b2 ;;
  Windows-X64) file=nsh-windows-x86_64.zip; sha=d2301b25c0356f74ff3fdbcf738a527f0eaec168ede43b5263639e7460073430 ;;
  Windows-ARM64) file=nsh-windows-arm64.zip; sha=d1f85ef423a95f34018ac3995e8ffd6a31f163f0d7d5bff82ad8c7e27293a606 ;;
  *) echo "不支持的构建主机 $RUNNER_OS-$RUNNER_ARCH" >&2; exit 1 ;;
esac
cd "$RUNNER_TEMP"
curl -fsSL --retry 4 -o "$file" "https://github.com/longbridge/nsh/releases/download/v0.12.0/$file"
if [[ $RUNNER_OS == macOS ]]; then
  echo "$sha  $file" | shasum -a 256 -c -
else
  echo "$sha  $file" | sha256sum -c -
fi
if [[ $RUNNER_OS == Windows ]]; then
  # 指定 Windows 自带的 bsdtar，避免依赖 unzip 或误用 Git Bash 的 GNU tar。
  "$(cygpath -S)/tar.exe" -xf "$file"
  ./nsh/bin/nsh.exe --version
  cygpath -w "$PWD/nsh/bin" >> "$GITHUB_PATH"
  rustc_path=$(rustup which rustc)
  echo "RUSTC=$rustc_path" >> "$GITHUB_ENV"
else
  tar -xzf "$file"
  ./nsh/bin/nsh --version
  echo "$PWD/nsh/bin" >> "$GITHUB_PATH"
  if [[ $RUNNER_OS == macOS ]]; then
    # Xcode 构建阶段会重建 PATH，脚本明确保留 Cargo 的 bin 目录。
    cargo_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
    mkdir -p "$cargo_bin"
    ln -s "$PWD/nsh/bin/nsh" "$cargo_bin/nsh"
    echo "$cargo_bin" >> "$GITHUB_PATH"
  fi
fi
