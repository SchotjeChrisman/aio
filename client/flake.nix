{
  description = "AIO client: a dev shell to run the desktop client and the gallery on Linux";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { nixpkgs, ... }:
    let
      forEachSystem = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ];
    in
    {
      devShells = forEachSystem (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          # clang, cmake and ninja build the Linux runner; flutter_secure_storage keeps
          # the device key in the desktop's secret store through libsecret.
          default = pkgs.mkShell {
            packages = with pkgs; [ flutter clang cmake ninja pkg-config gtk3 libsecret ];
          };
        });
    };
}
