-- Reads the palette amane's Neovim integration writes to
-- ~/.local/state/amane/nvim-palette.lua. Keeping this in one place lets both
-- the colorscheme and lualine follow the wallpaper when the integration is on.
local M = {}

M.path = vim.fs.joinpath(vim.uv.os_homedir(), ".local", "state", "amane", "nvim-palette.lua")

---@return table|nil
function M.read()
  local file = io.open(M.path, "r")
  if not file then
    return nil
  end
  file:close()

  local chunk = loadfile(M.path)
  if not chunk then
    return nil
  end

  local ok, palette = pcall(chunk)
  if not ok or type(palette) ~= "table" or type(palette.palette) ~= "table" then
    return nil
  end

  return palette
end

-- Calls `on_change` whenever amane rewrites the palette file. The file is
-- replaced by rename, so watch its directory rather than the file inode.
function M.watch(on_change)
  local uv = vim.uv or vim.loop
  local dir = vim.fs.dirname(M.path)
  vim.fn.mkdir(dir, "p")

  local handle = uv.new_fs_event()
  if not handle then
    return
  end

  local timer = uv.new_timer()
  local reload = vim.schedule_wrap(on_change)

  handle:start(dir, {}, function(err, filename)
    if err then
      return
    end
    if filename and filename ~= vim.fs.basename(M.path) then
      return
    end
    -- The write is atomic (partial file then rename), but debounce anyway so
    -- one change never recompiles the colorscheme twice.
    timer:stop()
    timer:start(80, 0, reload)
  end)

  -- Keep the handles reachable for as long as Neovim runs.
  M._watcher = { handle = handle, timer = timer }
end

return M
