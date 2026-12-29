-- IMPORTANT!: It is necessary to apply the colorscheme synchronously during
-- startup or the colors come out wrong.
--
-- There is something that automatically links Treesitter highlight
-- groups to generic ones on startup if custom colors or styles are not assigned
-- to Treesitter groups in time. For example `@variable.builtin` gets linked to
-- `TSVariableBuiltin` which gets linked to `Special`. Colors and styles applied
-- to the Treesitter groups after they are linked are ignored.

return {
  "catppuccin/nvim",
  name = "catppuccin",
  lazy = false, -- Load immediately
  priority = 1000, -- Ensure it loads before other plugins
  opts = {
    compile = {
      enabled = true,
      path = vim.fn.stdpath("cache") .. "/catppuccin",
    },
    flavour = "mocha", -- latte, frappe, macchiato, mocha
    background = { -- :h background
      light = "latte",
      dark = "mocha",
    },
    transparent_background = true, -- disables setting the background color.
    term_colors = true,
    float = {
      transparent = true, -- if you would like floating windows to *also* be transparent
    },
    styles = { -- Handles the styles of general hi groups (see `:h highlight-args`):
      comments = { "italic" },
      conditionals = { "italic" },
      loops = {},
      functions = { "italic" },
      keywords = { "italic" },
      strings = {},
      variables = {},
      numbers = {},
      booleans = {},
      properties = {},
      types = {},
      operators = {},
      -- miscs = {}, -- Uncomment to turn off hard-coded styles
    },
    integrations = {
      blink_cmp = true,
      flash = true,
      grug_far = true,
      gitsigns = true,
      lsp_trouble = true,
      mason = true,
      markdown = true,
      mini = true,
      native_lsp = true,
      lsp_styles = { -- Handles the style of specific lsp hl groups (see `:h lsp-highlight`).
        underlines = {
          errors = { "italic" },
          hints = { "italic" },
          warnings = { "italic" },
          information = { "italic" },
        },
        virtual_text = {
          errors = "italic",
          hints = { "italic" },
          information = { "italic" },
          ok = { "italic" },
          warnings = "italic",
        },
        inlay_hints = {
          background = false,
        },
      },
      neotree = true,
      noice = true,
      semantic_tokens = true,
      snacks = true,
      treesitter = true,
      which_key = true,
    },
    custom_highlights = function(colors)
      local utils = require("catppuccin.utils.colors")
      -- Soft, readable diff backgrounds (blend with base for theme-adaptive tints)
      local add_bg = utils.blend(colors.green, colors.base, 0.20)
      local del_bg = utils.blend(colors.red, colors.base, 0.20)
      local change_bg = utils.blend(colors.blue, colors.base, 0.20)
      local hunk_bg = utils.blend(colors.sapphire, colors.base, 0.16)

      return {
        -- Tree-sitter diff highlights
        ["@diff.plus"] = { fg = colors.green, bg = add_bg },
        ["@diff.minus"] = { fg = colors.red, bg = del_bg },
        ["@diff.delta"] = { fg = colors.yellow, bg = change_bg },
        ["@diff.plus.sign"] = { fg = colors.green, bg = add_bg, style = { "bold" } },
        ["@diff.minus.sign"] = { fg = colors.red, bg = del_bg, style = { "bold" } },
        ["@diff.location"] = { fg = colors.sapphire, bg = hunk_bg, style = { "bold" } },

        -- Classic Vim diff highlights
        ["DiffAdd"] = { bg = add_bg },
        ["DiffDelete"] = { bg = del_bg, fg = colors.red },
        ["DiffChange"] = { bg = change_bg },
        ["DiffText"] = { bg = utils.blend(colors.blue, colors.base, 0.35), style = { "bold" } },
      }
    end,
  },
  config = function(_, opts)
    -- Valid flavours are: 'latte', 'frappe', 'macchiato', 'mocha'
    local dark_flavour = "mocha"
    local light_flavour = "latte"
    local amane = require("kiyo.utils.amane")

    -- amane's Neovim integration writes a wallpaper-derived Catppuccin palette
    -- (plus light/dark and ui colors) to ~/.local/state/amane/nvim-palette.lua.
    -- When it exists, override catppuccin's palette with it and match the
    -- shell's light/dark mode; otherwise keep stock Catppuccin as before.
    local applying = false
    local function apply()
      if applying then
        return
      end
      applying = true

      local palette = amane.read()
      local setup_opts = vim.deepcopy(opts)
      local flavour

      if palette then
        local colors = vim.deepcopy(palette.palette)
        setup_opts.color_overrides = {
          latte = colors,
          frappe = colors,
          macchiato = colors,
          mocha = colors,
        }
        flavour = palette.light and "latte" or "mocha"
        setup_opts.flavour = flavour
        local background = palette.light and "light" or "dark"
        if vim.o.background ~= background then
          vim.o.background = background
        end
      else
        flavour = vim.o.background == "light" and light_flavour or dark_flavour
        setup_opts.flavour = flavour
      end

      vim.g.catppuccin_flavour = flavour
      require("catppuccin").setup(setup_opts)
      vim.cmd.colorscheme("catppuccin-nvim")

      applying = false
    end

    apply()

    local autocmd = vim.api.nvim_create_autocmd
    local augroup = vim.api.nvim_create_augroup

    local group = augroup("custom_catppuccin_hooks", { clear = true })

    -- Switch flavors on background change; when amane's palette is active the
    -- shell's light/dark mode decides, so only refresh without changing it.
    autocmd("OptionSet", {
      group = group,
      pattern = "background",
      callback = function()
        if vim.startswith(vim.g.colors_name or "", "catppuccin") then
          if amane.read() then
            apply()
          else
            vim.cmd.Catppuccin(vim.v.option_new == "light" and light_flavour or dark_flavour)
          end
        end
      end,
    })

    -- Recolor open editors when amane changes the wallpaper palette.
    amane.watch(function()
      if vim.startswith(vim.g.colors_name or "", "catppuccin") then
        apply()
      end
    end)
  end,
}
