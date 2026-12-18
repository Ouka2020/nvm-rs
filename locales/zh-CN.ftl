activate_symlink_success = node {$version} 已激活。
activate_symlink_is_activated=node 已处于激活状态。
activate_symlink_no_version=尚未安装任何 node 版本。

deactivate_symlink_is_deactivated=node 已处于停用状态。
deactivate_symlink_success=node 已停用。

display_current_version=当前版本为 {$version}。
display_current_none=当前没有已启用的版本。
display_current_tips=提示：
display_current_tips_use={" "}* 运行 'nvm use x.x.x' 设置要使用的版本。
display_current_tips_ls_local={" "}* 运行 'nvm ls' 查看本地已安装的版本。
display_current_tips_ls_remote={" "}* 运行 'nvm ls --remote' 查看远程可用版本。
display_current_tips_install_latest={" "}* 运行 'nvm install latest' 安装最新版本。

npm_mirror_current=当前 NPM 镜像源：{$mirror}
npm_mirror_none=未设置 NPM 镜像源。
node_mirror_current=当前 Node 镜像源：{$mirror}
node_mirror_none=未设置 Node 镜像源。
node_mirror_select_prompt=使用哪个 Node.js 镜像？
node_mirror_text_prompt=请输入 Node.js 镜像地址：
npm_mirror_select_prompt=使用哪个 npm 镜像？
npm_mirror_text_prompt=请输入 npm 镜像地址：
root_current=当前根目录：{$root}
root_none=未设置根目录。

setup_symlink_prompt=使用哪个目录作为符号链接路径？
setup_symlink_help=提示：符号链接路径必须不存在。
setup_root_prompt=使用哪个目录作为 Node 存储根目录？
setup_finished=设置完成。请重启控制台以更新环境变量。

checksum_prompt=校验中...
checksum_failed=失败。
checksum_ok=成功。
checksum_skip=跳过。
install_success={$version} 安装完成。

zip_extracting_template=正在解压 [{"{"}bar:40{"}"}] [{"{"}percent:.2{"}"}%]

list_local_none=尚未安装任何版本。
list_local_in_use={" "}<- 当前使用中
list_remote_note={" "}* 注意：列表仅显示最新的 {$count} 个版本，更多信息请访问 https://nodejs.org/en/。

switch_success=已切换到 {$version}。
uninstall_success={$version} 卸载完成。

root_path_not_exist=路径 {$path} 不存在。
root_path_not_dir=路径 {$path} 不是目录。

install_version_exists=版本 {$version} 已安装。
install_invalid_url=无效的 URL：{$url}
install_checksum_failed=SHA256 校验失败：{$file}
checksum_not_found=未找到校验和：{$package}
extract_illegal_path=压缩包内存在非法路径：{$path}

switch_version_not_installed=版本 {$version} 未安装。
switch_version_already_used=版本 {$version} 已在使用中。

uninstall_need_exact_version=卸载时版本必须是具体版本号，不能使用 'latest' 或 'lts'。
uninstall_version_not_installed=版本 {$version} 未安装。
uninstall_version_in_use=版本 {$version} 正在使用中，无法卸载。

version_latest_not_found=未找到最新版本。
version_lts_not_found=未找到 LTS 版本。
version_not_exists=版本 {$version} 不存在。

symlink_validator_not_dir=符号链接路径必须是一个目录。
root_validator_not_dir=必须是一个目录。
url_validator_invalid=必须是有效的 URL。
url_validator_protocol=仅支持 HTTP 和 HTTPS 协议。

clap_about=管理 Node.js 版本的工具。
clap_lang_id_help=要使用的语言标识符，"auto" 表示使用系统默认语言。
clap_install_about=安装指定的 Node 版本。
clap_install_version_help=版本可以是具体版本号、"latest"（当前最新版本）或 "lts"（最近的 LTS 版本）。[可选值：<semver>（如 1.1.0）、lts、latest]
clap_install_skip_help=跳过对下载文件的校验。
clap_uninstall_about=卸载指定的 Node 版本。
clap_uninstall_version_help=要卸载的版本。
clap_list_about=列出已安装的 Node.js 版本。
clap_list_remote_help=显示在线可用版本。
clap_on_about=启用 Node.js 版本管理。
clap_off_about=停用 Node.js 版本管理。
clap_root_about=显示或设置 nvm 存储不同 Node.js 版本的目录。若未指定 <path>，则显示当前根目录。
clap_root_path_help=要设置为根目录的路径。
clap_current_about=显示当前启用的版本。
clap_node_mirror_about=显示或设置 Node 镜像源。默认为 https://nodejs.org/dist/。留空 [url] 使用默认地址。
clap_node_mirror_url_help=要使用的 Node 镜像地址。留空 [url] 使用默认地址。
clap_npm_mirror_about=显示或设置 npm 镜像源。默认为 https://github.com/npm/cli/archive/。留空 [url] 使用默认地址。
clap_npm_mirror_url_help=要使用的 npm 镜像地址。留空 [url] 使用默认地址。
clap_use_about=切换到指定版本。可以使用 "latest"、"lts" 或 "newest"。"newest" 表示最新安装的版本。
clap_use_version_help=要使用的版本。
clap_setup_about=初始化设置应用。
clap_usage_heading=用法:
clap_arguments_heading=参数:
clap_options_heading=选项:
clap_commands_heading=命令:
clap_help_arg_help=打印帮助信息
clap_help_arg_long_more=打印帮助信息（使用 '--help' 查看更多）
clap_help_arg_long_summary=打印帮助信息（使用 '-h' 查看摘要）
clap_version_arg_help=打印版本信息
clap_help_subcommand_about=打印帮助信息或指定子命令的帮助信息
clap_help_subcommand_arg_help=打印指定子命令的帮助信息

i18n_lang_not_found=语言 {$lang} 不可用，已回退到英文。
