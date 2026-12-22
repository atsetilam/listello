# Retained from tiny-dfr (https://github.com/AsahiLinux/tiny-dfr)
# Copyright The Asahi Linux Contributors
# SPDX-License-Identifier: MIT
#
# Build all three listello programs and install the same files as the distribution packages.
{
  description = "listello: a widget manager for the MacBook Pro Touch Bar, on Linux";
  inputs = { nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05"; };
  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
      pkgsFor = forAllSystems (system: import nixpkgs { inherit system; });
    in rec {
      packages = forAllSystems (system:
        let
          pkgs = pkgsFor.${system};
          # cxx-qt asks qmake for one directory each for headers, .prl files and
          # tools. Nix splits these across Qt Base and Declarative and their outputs.
          qt = pkgs.symlinkJoin {
            name = "listello-qt-build";
            paths = pkgs.lib.concatMap (p: map (o: p.${o}) p.outputs)
              [ pkgs.qt6.qtbase pkgs.qt6.qtdeclarative ];
          };
          # Keep Qt's directory layout, but resolve each query in the joined tree.
          # qmake can return absolute qtbase paths even with a custom qt.conf.
          qmake = pkgs.writeShellScript "listello-qmake" ''
            qmake=${qt}/bin/qmake
            if [ ! -x "$qmake" ]; then qmake=${qt}/bin/qmake6; fi
            if [ "$1" = -query ] && [ "$#" = 2 ]; then
              set -o pipefail
              "$qmake" "$@" | ${pkgs.gnused}/bin/sed -E 's|^${builtins.storeDir}/[^/]+|${qt}|'
            else
              exec "$qmake" "$@"
            fi
          '';
        in {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "listello";
            version = "0.1.2";
            src = ./.;
            cargoLock = { lockFile = ./Cargo.lock; };
            cargoBuildFlags = [ "-p" "listello-core" "-p" "listello-agent" "-p" "listello-settings" ];
            nativeBuildInputs = [
              pkgs.pkg-config
              pkgs.clang
              pkgs.rustPlatform.bindgenHook
              pkgs.qt6.wrapQtAppsHook
            ];
            buildInputs = [
              pkgs.cairo
              pkgs.libinput
              pkgs.freetype
              pkgs.fontconfig
              pkgs.glib
              pkgs.pango
              pkgs.gdk-pixbuf
              pkgs.libxml2
              pkgs.librsvg
              pkgs.systemd
              pkgs.dbus
              pkgs.pipewire
              pkgs.wayland
              pkgs.libglvnd
              pkgs.qt6.qtbase
              pkgs.qt6.qtdeclarative
              pkgs.qt6.qtsvg
              pkgs.qt6.qtwayland
              pkgs.kdePackages.kirigami
              pkgs.kdePackages.qqc2-desktop-style
            ];

            preBuild = ''
              export QMAKE=${qmake}
            '';

            postPatch = ''
              substituteInPlace etc/systemd/{system/listello-core,user/listello-agent}.service \
                share/applications/org.listello.*.desktop \
                --replace-fail /usr/bin/listello- "$out/bin/listello-"
              substituteInPlace crates/listello-core/src/{config,main}.rs \
                crates/listello-settings/src/bridge.rs \
                --replace-fail /usr/share/listello "$out/share/listello"
            '';

            installPhase = ''
              runHook preInstall
              make install BIN=target/${pkgs.stdenv.hostPlatform.rust.rustcTarget}/release \
                DESTDIR="$TMPDIR/stage"
              mkdir -p "$out"
              mv "$TMPDIR/stage/usr/"* "$out/"
              runHook postInstall
            '';

            # KWin matches the agent's executable against its desktop entry.
            dontWrapQtApps = true;
            preFixup = ''
              wrapQtApp "$out/bin/listello-settings"
            '';
          };
        });

      devShells = forAllSystems (system:
        let pkgs = pkgsFor.${system};
        in {
          default = pkgs.mkShell {
            inputsFrom = [ packages.${system}.default ];
            shellHook = packages.${system}.default.preBuild;
            packages = [ pkgs.rustfmt pkgs.rust-analyzer ];
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          };
        });
    };
}
