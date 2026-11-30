{ config, pkgs, ... }:

{
  home.username = "caleb";
  home.homeDirectory = "/home/caleb";
  home.stateVersion = "26.05";  # match your nixpkgs release, don't change after first build

  home.sessionVariables = {
    EDITOR = "hx";
  };

  # packages available in your shell
  home.packages = with pkgs; [
    cursor-cli
    github-cli
    cursor-cli
    zls
    julia
    eza
    jujutsu
  ];

  programs.helix = {
    enable = true;
  };
  xdg.configFile."helix/config.toml".source = ./config/helix.toml;

  programs.gpg.enable = true;

  programs.rex.enable = true;
  services.rex.enable = true;

  # Needed for rex's SSH TERM fallback in ~/.ssh/config
  programs.ssh = {
    enable = true;
    enableDefaultConfig = false;

    settings."*" = {
      ForwardAgent = false;
      AddKeysToAgent = "no";
      Compression = false;
      ServerAliveInterval = 0;
      ServerAliveCountMax = 3;
      HashKnownHosts = false;
      UserKnownHostsFile = "~/.ssh/known_hosts";
      ControlMaster = "no";
      ControlPath = "~/.ssh/master-%r@%n:%p";
      ControlPersist = "no";
    };
  };

  programs.git = {
    enable = true;
    settings.user = {
      name = "Caleb O'Neal";
      email = "caleboneal07@gmail.com";
    };
    signing = {
      # signByDefault = true;
    };
  };

  programs.direnv = {
    enable = true;
    nix-direnv.enable = true;
  };

  programs.bash = {
    enable = true;
    enableCompletion = true;
    shellOptions = [
      "histappend"
      "checkwinsize"
      "dotglob"
      "extglob"
      "globstar"
      "checkjobs"
    ];
    shellAliases = {
      ls = "eza --group-directories-first";
    };
    historyControl = [
      "ignoreboth"
      "erasedups"
    ];
    historySize = 50000;
    historyFileSize = 100000;
    initExtra = ''
      if command -v rex >/dev/null 2>&1; then
        source <(rex completion bash)
      fi

      export PROMPT_COMMAND="history -a; history -c; history -r; ''${PROMPT_COMMAND}"
    '';
  };

  programs.fzf = {
    enable = true;
    enableBashIntegration = true;
  };

  programs.starship = {
    enable = true;
  };
  xdg.configFile."starship.toml".source = ./config/starship.toml;

  programs.home-manager.enable = true;
}
