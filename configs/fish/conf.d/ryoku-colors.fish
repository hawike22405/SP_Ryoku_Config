# Ryoku palette for fish and fzf. Rendered by the theme daemon; do not edit.
#
# Dropped straight into conf.d, which fish sources on its own, so nothing in the
# shipped config has to include it. Your ~/.config/fish/user.fish loads last and
# still wins.

# Syntax highlighting.
set -g fish_color_normal e1e1e8
set -g fish_color_command a8c5fd
set -g fish_color_keyword dbbade
set -g fish_color_quote bcc4da
set -g fish_color_redirection c2c4ce
set -g fish_color_end dbbade
set -g fish_color_error fcb2a9
set -g fish_color_param e1e1e8
set -g fish_color_option c2c4ce
set -g fish_color_comment c2c4ce
set -g fish_color_selection --background=25426e
set -g fish_color_operator dbbade
set -g fish_color_escape bcc4da
set -g fish_color_autosuggestion c2c4ce
set -g fish_color_cancel fcb2a9
set -g fish_color_search_match --background=25426e
set -g fish_color_valid_path --underline

# Completion pager.
set -g fish_pager_color_progress c2c4ce
set -g fish_pager_color_prefix a8c5fd
set -g fish_pager_color_completion e1e1e8
set -g fish_pager_color_description c2c4ce
set -g fish_pager_color_selected_background --background=25426e

# fzf takes the same palette, so Ctrl-R and Ctrl-T match the terminal they open
# in. Appended to whatever options are already set rather than replacing them.
set -gx FZF_DEFAULT_OPTS "$FZF_DEFAULT_OPTS \
--color=fg:#e1e1e8,bg:-1,hl:#a8c5fd \
--color=fg+:#e1e1e8,bg+:#25426e,hl+:#a8c5fd \
--color=info:#bcc4da,prompt:#a8c5fd,pointer:#dbbade \
--color=marker:#dbbade,spinner:#bcc4da,header:#c2c4ce \
--color=border:#3e4148"
