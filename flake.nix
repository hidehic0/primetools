{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs =
    inputs@{
      nixpkgs,
      flake-parts,
      ...
    }:
    let
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
        "x86_64-linux"
      ];
    in
    flake-parts.lib.mkFlake { inherit inputs; } {
      inherit systems;

      perSystem =
        {
          system,
          config,
          self',
          inputs',
          pkgs,
          ...
        }:
        let
          toolchain = pkgs.rust-bin.stable.latest.default;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };

          # You should change package name and version
          executable = rustPlatform.buildRustPackage {
            name = "primetools";

            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
          };
        in
        {
          _module.args.pkgs = import inputs.nixpkgs {
            inherit system;

            overlays = [ inputs.rust-overlay.overlays.default ];
          };

          # devshells
          devShells.default = pkgs.mkShell {
            packages =
              with pkgs;
              [
                cargo-about
              ]
              ++ [ toolchain ];
          };

          packages.default = executable;
        };
    };
}
