#!/bin/sh

bindkey '^[w' kill-region

# Cut selected region (or entire prompt line) to system clipboard with Ctrl+X
function cut-to-clipboard() {
  local text=""
  if (( REGION_ACTIVE )); then
    zle kill-region
    text="$CUTBUFFER"
  elif [[ -n "$BUFFER" ]]; then
    text="$BUFFER"
    CUTBUFFER="$BUFFER"
    BUFFER=""
    CURSOR=0
  else
    return 0
  fi

  if [[ -n "$text" ]]; then
    if (( $+commands[wl-copy] )); then
      print -rn -- "$text" | wl-copy
    elif (( $+commands[pbcopy] )); then
      print -rn -- "$text" | pbcopy
    elif (( $+commands[xclip] )); then
      print -rn -- "$text" | xclip -selection clipboard
    fi
  fi
}
zle -N cut-to-clipboard
bindkey -M emacs '^X' cut-to-clipboard
bindkey -M viins '^X' cut-to-clipboard
bindkey -M vicmd '^X' cut-to-clipboard

if (( $+commands[sesh] )); then
  function sesh-sessions-widget() {
    {
      exec </dev/tty
      exec <&1
      local session
      session=$(sesh list -t -c | fzf --height 40% --reverse --border-label ' sesh sessions ' --border --prompt '⚡  ')
      [[ -z "$session" ]] && return
      sesh connect "$session"
    }
  }
  zle -N sesh-sessions-widget

  function sesh-zoxide-widget() {
    {
      exec </dev/tty
      exec <&1
      local session
      # -i removed to fix connection string issues
      session=$(sesh list -H -z | fzf --height 40% --reverse --border-label ' sesh zoxide ' --border --prompt '⚡  ')
      [[ -z "$session" ]] && return
      sesh connect "$session"
    }
  }
  zle -N sesh-zoxide-widget

  # Sesh bindings (this file is sourced from zvm_after_init, so direct bindkey works)
  bindkey -M viins '^[f' sesh-zoxide-widget
  bindkey -M viins '^[s' sesh-sessions-widget
  bindkey -M vicmd '^[f' sesh-zoxide-widget
  bindkey -M vicmd '^[s' sesh-sessions-widget
fi
