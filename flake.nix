{
  description = "National universities API powered by Lyren";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    lyren.url = "tarball+https://github.com/lyren-lang/lyren/archive/0ee7771fb36850621df5bd172aa5eddbec4fb0a596dfc5bc2e07aa5c89254d56.tar.gz?narHash=sha256-OuFsnjvJXX99nhpWx4RaxvzZfEX2qipYxbmnFef%2BD1E%3D";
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
