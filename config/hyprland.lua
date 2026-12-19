-- Hyprland 0.55+ z Lua. Włącz blur globalnie, jeśli jeszcze nie działa.
hl.config({ decoration = { blur = { enabled = true, size = 6, passes = 3 } } })
hl.window_rule({match = { class = "^pl[.]nexus[.]Synergia.*$" }, float = true, rounding = 24, border_size = 0 })
hl.bind("SUPER + N", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.local/bin/nexus --toggle"))
