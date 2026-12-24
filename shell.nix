let 
  nixpkgs=fetchTarball "https://github.com/NixOS/nixpkgs/tarball/nixos-26.11";
  pkgs=import nixpkgs {config={};overlays=[];};
in 
pkgs. mkShell{
    packages=with pkgs;
    [cargo rustc clippy rustfmt rust-analyzer];
    
    RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}
