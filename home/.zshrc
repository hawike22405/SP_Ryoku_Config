# ==============================================================================
#                        TRENDING & MODERN ZSH CONFIG
#                     Powered by Oh My Zsh & Modern CLI
# ==============================================================================

# Enable Powerlevel10k instant prompt / fast init if available
export ZSH="$HOME/.oh-my-zsh"

# ------------------------------------------------------------------------------
# Oh My Zsh Configuration
# ------------------------------------------------------------------------------
ZSH_THEME="robbyrussell"

# Preferred plugins for maximum productivity and velocity
plugins=(
  git
  sudo
  copypath
  copyfile
  extract
  colored-man-pages
  zsh-autosuggestions
  zsh-syntax-highlighting
)

# Source Oh My Zsh
[[ -f "$ZSH/oh-my-zsh.sh" ]] && source "$ZSH/oh-my-zsh.sh"

# ------------------------------------------------------------------------------
# Starship Prompt (Fast, Modern, Aesthetic)
# ------------------------------------------------------------------------------
if command -v starship >/dev/null 2>&1; then
  eval "$(starship init zsh)"
fi

# ------------------------------------------------------------------------------
# Smart Directory Jumper (zoxide replaces cd)
# ------------------------------------------------------------------------------
if command -v zoxide >/dev/null 2>&1; then
  eval "$(zoxide init zsh --cmd cd)"
fi

# ------------------------------------------------------------------------------
# Fuzzy Finder (fzf)
# ------------------------------------------------------------------------------
if command -v fzf >/dev/null 2>&1; then
  eval "$(fzf --zsh 2>/dev/null || fzf --init 2>/dev/null || true)"
  export FZF_DEFAULT_OPTS="--height 40% --layout=reverse --border --prompt='🔍 ' --pointer='▶' --marker='✓'"
fi

# ------------------------------------------------------------------------------
# History Configuration (Supercharged & Shared)
# ------------------------------------------------------------------------------
HISTFILE="$HOME/.zsh_history"
HISTSIZE=50000
SAVEHIST=50000

setopt EXTENDED_HISTORY          # Write timestamps to history
setopt SHARE_HISTORY             # Share history between all active sessions
setopt HIST_EXPIRE_DUPS_FIRST    # Expire duplicate entries first when trimming
setopt HIST_IGNORE_DUPS          # Don't record an entry that was just recorded
setopt HIST_IGNORE_ALL_DUPS      # Delete old duplicate entries on new command
setopt HIST_FIND_NO_DUPS         # Do not display a line previously found
setopt HIST_IGNORE_SPACE         # Don't record entries starting with space
setopt HIST_SAVE_NO_DUPS         # Don't write duplicate entries in the history file
setopt HIST_REDUCE_BLANKS        # Remove superfluous blanks before recording
setopt AUTO_CD                   # Just type directory name to cd into it
setopt INTERACTIVE_COMMENTS      # Allow comments even in interactive shell

# Case-insensitive tab completion & colored menu
zstyle ':completion:*' matcher-list 'm:{a-zA-Z}={A-Za-z}' 'r:|[._-]=* r:|=*' 'l:|=* r:|=*'
zstyle ':completion:*' menu select

# ------------------------------------------------------------------------------
# Modern CLI Tool Aliases
# ------------------------------------------------------------------------------
# eza (Next-gen ls replacement with git status & icons)
if command -v eza >/dev/null 2>&1; then
  alias ls='eza --icons=auto --group-directories-first'
  alias ll='eza -lh --icons=auto --group-directories-first --git'
  alias la='eza -lha --icons=auto --group-directories-first --git'
  alias lt='eza --tree --level=2 --icons=auto'
  alias lta='eza --tree --level=2 --icons=auto -a'
fi

# bat (Next-gen cat replacement with syntax highlighting)
if command -v bat >/dev/null 2>&1; then
  alias cat='bat --paging=never --style=plain'
  alias bcat='bat'
fi

# Safety & Convenience Aliases
alias cp='cp -iv'
alias mv='mv -iv'
alias rm='rm -I --preserve-root'
alias df='df -h'
alias free='free -m'
alias mkdir='mkdir -pv'

# Navigation Aliases
alias ..='cd ..'
alias ...='cd ../..'
alias ....='cd ../../..'
alias .....='cd ../../../..'

# Git Shortcuts
alias gs='git status'
alias ga='git add'
alias gc='git commit'
alias gcm='git commit -m'
alias gp='git push'
alias gl='git pull'
alias gd='git diff'
alias gco='git checkout'
alias gb='git branch'
alias glog='git log --oneline --decorate --graph -n 20'

# Package Manager Shortcuts (Arch / Pacman)
alias pacin='sudo pacman -S'
alias pacup='sudo pacman -Syu'
alias pacrem='sudo pacman -Rns'
alias pacs='pacman -Ss'
alias pacqi='pacman -Qi'

# Word jump with Ctrl + Left / Right
bindkey '^[[1;5D' backward-word
bindkey '^[[1;5C' forward-word

# Home / End keys
bindkey '^[[H' beginning-of-line
bindkey '^[[F' end-of-line

# ------------------------------------------------------------------------------
# Fastfetch / System Greeting (Disabled here: handled by ryoku.zsh below)
# ------------------------------------------------------------------------------
# if [[ -o interactive ]]; then
#   if command -v fastfetch >/dev/null 2>&1; then
#     fastfetch
#   elif command -v ryoku-fastfetch >/dev/null 2>&1; then
#     ryoku-fastfetch
#   fi
# fi

# ------------------------------------------------------------------------------
# Ryoku Platform Integration Hooks
# ------------------------------------------------------------------------------
[[ -r "$HOME/.config/zsh/ryoku.zsh" ]] && source "$HOME/.config/zsh/ryoku.zsh"
[[ -r "$HOME/.config/zsh/user.zsh" ]] && source "$HOME/.config/zsh/user.zsh"
export CUDA_HOME=/opt/cuda
export PATH="$CUDA_HOME/bin:$PATH"
