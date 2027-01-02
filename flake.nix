{
  description = "Avalonix - a free and open-source music player built with Tauri";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f {
            inherit system;
            pkgs = nixpkgs.legacyPackages.${system};
          }
        );
    in
    {
      packages = forAllSystems (
        { pkgs, ... }:
        let
          inherit (pkgs) lib;

          version = "0.1.0";

          frontendSrc = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./package.json
              ./package-lock.json
              ./index.html
              ./vite.config.ts
              ./tsconfig.json
              ./src
              ./public
            ];
          };

          frontend = pkgs.buildNpmPackage {
            pname = "avalonix-frontend";
            inherit version;
            src = frontendSrc;
            npmDepsHash = "sha256-VToXS6pDMg+rQznVgaUHVWxkV0b7wwew0omCLPrROdQ=";
            npmBuildScript = "build";

            installPhase = ''
              runHook preInstall
              mkdir -p $out
              cp -r dist $out/dist
              runHook postInstall
            '';
          };

          backendSrc = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./src-tauri/Cargo.toml
              ./src-tauri/Cargo.lock
              ./src-tauri/build.rs
              ./src-tauri/tauri.conf.json
              ./src-tauri/capabilities
              ./src-tauri/icons
              ./src-tauri/src
              ./src-tauri/avalonix_api
            ];
          };
        in
        {
          avalonix = pkgs.rustPlatform.buildRustPackage {
            pname = "avalonix";
            inherit version;
            src = backendSrc;
            cargoRoot = "src-tauri";
            buildAndTestSubdir = "src-tauri";
            cargoLock.lockFile = ./src-tauri/Cargo.lock;
            buildFeatures = [ "tauri/custom-protocol" ];

            nativeBuildInputs = with pkgs; [
              pkg-config
              wrapGAppsHook3
            ];

            buildInputs = with pkgs; [
              (alsa-lib-with-plugins.override {
                plugins = [
                  alsa-plugins
                  pipewire
                ];
              })
              cairo
              dbus
              gdk-pixbuf
              glib
              glib-networking
              gsettings-desktop-schemas
              gtk3
              harfbuzz
              libayatana-appindicator
              librsvg
              libsoup_3
              pango
              webkitgtk_4_1
            ];

            preBuild = ''
              cp -r ${frontend}/dist dist
            '';

            preFixup = ''
              gappsWrapperArgs+=(--prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath [ pkgs.libayatana-appindicator ]}")
            '';

            doCheck = false;

            meta = {
              description = "Avalonix music player";
              homepage = "https://github.com/AvalonixPlayer/Avalonix";
              license = lib.licenses.mit;
              mainProgram = "avalonix";
              platforms = lib.platforms.linux;
            };
          };

          default = self.packages.${pkgs.stdenv.hostPlatform.system}.avalonix;
        }
      );

      apps = forAllSystems (
        { system, ... }:
        {
          default = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/avalonix";
          };
        }
      );

      devShells = forAllSystems (
        { pkgs, ... }:
        {
          default = pkgs.mkShell {
            inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.default ];
            packages = with pkgs; [
              cargo
              nodejs
              pnpm
              rust-analyzer
              rustc
              rustfmt
              clippy
            ];
          };
        }
      );

      formatter = forAllSystems ({ pkgs, ... }: pkgs.nixfmt);
    };
}
