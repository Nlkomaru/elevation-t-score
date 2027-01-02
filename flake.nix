{
  description = "National universities API powered by Lyren";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    lyren.url = "tarball+https://github.com/lyren-lang/lyren/archive/main.tar.gz?narHash=sha256-oywC8G2jkr26/9gw3AE4Ms6pSHeQDUpcoE28So/nRNM%3D";
  };

  outputs =
    {
      self,
      nixpkgs,
      lyren,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f {
            inherit system;
            pkgs = nixpkgs.legacyPackages.${system};
            lyrenPkg = lyren.packages.${system}.lyren;
          }
        );
    in
    {
      devShells = forAllSystems (
        { pkgs, lyrenPkg, ... }:
        {
          default = pkgs.mkShell {
            packages = [
              lyrenPkg
              pkgs.nodejs_26
            ];
          };
        }
      );
    };
}
