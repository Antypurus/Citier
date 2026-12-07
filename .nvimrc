nnoremap <C-b> <cmd>lua require("overseer").run_task({ name = "cargo build" })<CR>
nnoremap <F5> :!cargo run<CR>
