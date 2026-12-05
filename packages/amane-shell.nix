{
  lib,
  pkgs,
  amaneSrc,
  shellSrc,
}:

let
  # Same link set the amane flake uses for the CLI and for shells it compiles.
  libraries = with pkgs; [
    fontconfig
    freetype
    expat
    wayland
    libxkbcommon
    vulkan-loader
    libpulseaudio
    linux-pam
  ];
in
pkgs.rustPlatform.buildRustPackage {
  pname = "amane-shell";
  version = "0.1.0";

  src = pkgs.runCommand "amane-shell-src" { } ''
    mkdir -p $out/src $out/vendor/amane
    cp -r ${shellSrc}/. $out/src/
    cp -r ${amaneSrc}/src $out/vendor/amane/
    cp ${amaneSrc}/Cargo.toml ${amaneSrc}/Cargo.lock $out/vendor/amane/

    # Library tree has no cli/ members; drop the workspace table so cargo
    # treats it as a plain path dependency of our shell package.
    sed -i '/^\[workspace\]/,$d' $out/vendor/amane/Cargo.toml

    cat > $out/Cargo.toml <<'EOF'
[package]
name = "amane-shell"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "amane-shell"
path = "src/main.rs"

[dependencies]
amane = { path = "vendor/amane" }

[workspace]
EOF

    # Pin deps to the same lock amane ships / amane compile uses.
    cp ${amaneSrc}/Cargo.lock $out/Cargo.lock
  '';

  # Readable at eval time (flake input source); mirrors the copy inside src.
  cargoLock.lockFile = amaneSrc + "/Cargo.lock";

  doCheck = false;

  nativeBuildInputs = with pkgs; [
    pkg-config
    makeWrapper
  ];

  buildInputs = libraries;

  # pam is linked by name; vulkan/wayland need to be findable at runtime.
  postFixup = with pkgs; ''
    wrapProgram $out/bin/amane-shell \
      --prefix LIBRARY_PATH : ${lib.makeLibraryPath [ linux-pam ]} \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath [ vulkan-loader wayland ]}
  '';

  meta = {
    description = "Amane desktop shell built from this flake's config/amane";
    mainProgram = "amane-shell";
  };
}
