{
  description = "Efi Doom flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
    fenix.url = "github:nix-community/fenix";
  };

  outputs = { self, nixpkgs, crane, flake-utils, fenix, ... }@inputs :
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        crane = inputs.crane.mkLib pkgs;
        toolchain = fenix.packages.${system}.fromToolchainFile {
          file = ./rust-toolchain.toml;
          sha256 = "sha256-qd4wSkwz4JclURPHYV67uLzYcreME2kmkVGogQIzvMM=";
        };
        craneLib = crane.overrideToolchain toolchain;      
      in
      {
        devShells.default = craneLib.devShell {
          packages = [
            toolchain
            pkgs.just 
            pkgs.qemu  
            pkgs.gdb
            pkgs.llvmPackages.clang

	  ];

	  LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
  	  BINDGEN_EXTRA_CLANG_ARGS = "-isystem ${pkgs.glibc.dev}/include -I${pkgs.libclang.lib}/lib/clang/${pkgs.clang.version}/include";
        };
      });
}
