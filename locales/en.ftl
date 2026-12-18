activate_symlink_success = node {$version} is activated.
activate_symlink_is_activated=node is already activated.
activate_symlink_no_version=no node version installed

deactivate_symlink_is_deactivated=node is already deactivated.
deactivate_symlink_success=node is deactivated.

display_current_version=current version is {$version}
display_current_none=No current version.
display_current_tips=Tips:
display_current_tips_use={" "}* Run 'nvm use x.x.x' to set a version.
display_current_tips_ls_local={" "}* Run 'nvm ls' to list available versions locally.
display_current_tips_ls_remote={" "}* Run 'nvm ls --remote' to list available versions online.
display_current_tips_install_latest={" "}* Run 'nvm install latest' to install the latest version.

npm_mirror_current=Current NpmMirror: {$mirror}
npm_mirror_none=No NpmMirror set.
node_mirror_current=Current NodeMirror: {$mirror}
node_mirror_none=No NodeMirror set.
node_mirror_select_prompt=Which mirror to use for nodejs?
node_mirror_text_prompt=Please input the node mirror address:
npm_mirror_select_prompt=Which mirror to use for npm?
npm_mirror_text_prompt=Please input the npm mirror address:
root_current=Current Root: {$root}
root_none=No Root set.

setup_symlink_prompt=Which directory to use as the symlink path?
setup_symlink_help=Tip: The symlink must already exist.
setup_root_prompt=Which directory to use as the node store root?
setup_finished=Finished. Please restart the console to update the environment.

checksum_prompt=checksum...
checksum_failed=failed.
checksum_ok=OK.
checksum_skip=skip.
install_success=install {$version} completed.

zip_extracting_template=extracting [{"{"}bar:40{"}"}] [{"{"}percent:.2{"}"}%]

list_local_none=No versions are installed.
list_local_in_use={" "}<- In use
list_remote_note={" "}* Note: The list only shows the latest {$count} versions. Visit https://nodejs.org/en/ for more info.

switch_success=switch to {$version} success.
uninstall_success=uninstall {$version} completed.

root_path_not_exist=path {$path} does not exist
root_path_not_dir=path {$path} is not a directory

install_version_exists=version {$version} already installed
install_invalid_url=invalid url: {$url}
install_checksum_failed=sha256 checksum failed: {$file}
checksum_not_found=checksum not found: {$package}
extract_illegal_path=illegal path in archive: {$path}

switch_version_not_installed=version {$version} not installed
switch_version_already_used=version {$version} is already used

uninstall_need_exact_version=The version must be a specific version. Can not use 'latest' or 'lts' to uninstall.
uninstall_version_not_installed=version {$version} not installed
uninstall_version_in_use=version {$version} is in use, can not uninstall it

version_latest_not_found=No latest version found.
version_lts_not_found=No LTS version found.
version_not_exists=version {$version} not exists.

symlink_validator_not_dir=The symlink path must be a directory.
root_validator_not_dir=Must be a directory.
url_validator_invalid=Must be a valid URL.
url_validator_protocol=Only HTTP and HTTPS protocols are supported.

clap_about=A tool to manage Node.js versions.
clap_lang_id_help=The language identifier to use. "auto" for system default language.
clap_install_about=Install the target node version.
clap_install_version_help=The version can be a specific version, "latest" for the latest current version, or "lts" for the most recent LTS version. [possible values: <semver>(eg: 1.1.0), lts, latest]
clap_install_skip_help=Skip validation of the downloaded file.
clap_uninstall_about=The version must be a specific version.
clap_uninstall_version_help=The version to uninstall.
clap_list_about=List the node.js installations.
clap_list_remote_help=Show online available versions.
clap_on_about=Enable node.js version management.
clap_off_about=Disable node.js version management.
clap_root_about=Set the directory where nvm should store different versions of node.js. If <path> is not set, the current root will be displayed.
clap_root_path_help=The path to set as the root directory.
clap_current_about=Display active version.
clap_node_mirror_about=Set the node mirror. Defaults to https://nodejs.org/dist/. Leave [url] blank to use default url.
clap_node_mirror_url_help=The node mirror to use. Leave [url] blank to use default url.
clap_npm_mirror_about=Set the npm mirror. Defaults to https://github.com/npm/cli/archive/. Leave [url] blank to use default url.
clap_npm_mirror_url_help=The npm mirror to use. Leave [url] blank to use default url.
clap_use_about=Switch to use the specified version. Optionally use "latest", "lts", or "newest". "newest" is the latest installed version.
clap_use_version_help=The version to use.
clap_setup_about=Set up the application.
clap_usage_heading=Usage:
clap_arguments_heading=Arguments:
clap_options_heading=Options:
clap_commands_heading=Commands:
clap_help_arg_help=Print help
clap_help_arg_long_more=Print help (see more with '--help')
clap_help_arg_long_summary=Print help (see a summary with '-h')
clap_version_arg_help=Print version
clap_help_subcommand_about=Print this message or the help of the given subcommand(s)
clap_help_subcommand_arg_help=Print help for the subcommand(s)

i18n_lang_not_found=Language {$lang} is not available, falling back to English.
