{ pkgs, lib, ... }:

let
  tauriRuntimeLibs = lib.optionals pkgs.stdenv.isLinux [
    pkgs.webkitgtk_4_1
    pkgs.gtk3
    pkgs.libsoup_3
    pkgs.librsvg
    pkgs.glib
    pkgs.glib-networking
    pkgs.cairo
    pkgs.pango
    pkgs.gdk-pixbuf
    pkgs.atk
    pkgs.libayatana-appindicator
    pkgs.mesa
    pkgs.libglvnd
  ];
in
{
  # All Rust, Node, and native Tauri dependencies are resolved from this
  # single pinned nixpkgs revision (see devenv.yaml / devenv.lock), so the
  # resulting binaries never mix glibc/libcurl/libwebkit from different
  # nixpkgs generations (the cause of the EGL_BAD_ALLOC + GLIBC_2.43
  # mismatch crash seen when tools were pulled ad-hoc from the PATH).
  languages.rust = {
    enable = true;
    channel = "nixpkgs";
  };

  languages.javascript = {
    enable = true;
    package = pkgs.nodejs_22;
  };

  packages = [
    pkgs.rustfmt
    pkgs.clippy
    pkgs.rust-analyzer
    pkgs.just
    pkgs.pkg-config
    pkgs.xz
    pkgs.openssl
    pkgs.curl
  ] ++ tauriRuntimeLibs
    ++ lib.optionals pkgs.stdenv.isLinux [ pkgs.xdotool ];

  env = lib.mkMerge [
    {
      # Known workaround for WebKitGTK's EGL/DMA-BUF compositor crashing
      # (EGL_BAD_ALLOC / EGL_BAD_PARAMETER) on NixOS and some driver setups.
      WEBKIT_DISABLE_DMABUF_RENDERER = "1";
      # Fallback if the webview still crashes/renders blank on this GPU/driver:
      # LIBGL_ALWAYS_SOFTWARE = "1";
    }
    (lib.mkIf pkgs.stdenv.isLinux {
      LD_LIBRARY_PATH = lib.makeLibraryPath tauriRuntimeLibs;
    })
  ];

  enterShell = ''
    echo "🐕  Docs Dog dev shell (devenv)"
    echo "     rustc: $(rustc --version)"
    echo "     cargo: $(cargo --version)"
    echo "     node:  $(node --version)"
    echo ""
    echo "  If the Tauri webview still fails to render (blank/gray window),"
    echo "  uncomment LIBGL_ALWAYS_SOFTWARE in devenv.nix to force software GL."
    echo ""
  '';
}
