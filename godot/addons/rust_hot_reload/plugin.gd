# Plugin for re-building Rust code upon focus in the editor.

@tool
extends EditorPlugin

# ===== Constants ==============================================================

# Path to the Rust GDExtension configuration file.
const GDEXTENSION_FILEPATH: String = "res://ConwaysTrefoil.gdextension"
# Mapping of possible Cargo locations for popular environment variables.
const ENVIRONMENT_VARIABLE_TO_CARGO_LOCATION_MAP: Dictionary = {
	"CARGO_HOME": "bin",
	"HOME": ".cargo/bin",
	"USERPROFILE": ".cargo/bin",
}
# Path to the Rust crate's directory relative to the Godot project root.
const RUST_CRATE_DIRECTORY_PATH: String = "res://../rust"

# ===== Global States ==========================================================

# Background thread used for building the Cargo executable without blocking.
var background_cargo_build_process: Thread = null

# Location to the Cargo executable.
var cargo_executable_filepath: String = ""
# Location to the Cargo manifest (`Cargo.toml`).
var cargo_manifest_filepath: String = ""

# Location to the compiled/linked Rust library artifact.
var compiled_library_artifact_filepath: String = ""
# Time when the compiled/linked Rust library artifact was last touched.
var library_last_modified_time: int = 0

# ===== Helper Functions =======================================================


func process_cargo_build_outputs(
	process_exit_code: int,
	process_output_buffer: Array
) -> void:
	"""
	Process outputs of `cargo build`, and reload the GDExtension library if
	required.

	Parameters
	----------
	process_exit_code : int
		Exit code returned by `cargo build`.
	process_output_buffer : Array
		Captured standard output and errors from `cargo build`.
	"""

	# If the `cargo build` process is not running, skip.
	if background_cargo_build_process == null:
		return

	background_cargo_build_process.wait_to_finish()
	# Clean up the process.
	background_cargo_build_process = null

	# If `cargo build` failed, report `stderr` to Godot's error log.
	if process_exit_code != OK:
		push_error(
			"Cargo build failed!\n" +
			"".join(PackedStringArray(process_output_buffer))
		)
		return

	# Do not reload the extension if a new library was not created.
	if FileAccess.get_modified_time(compiled_library_artifact_filepath) == library_last_modified_time:
		return
	# Do not reload the extension while a scene is playing.
	if EditorInterface.is_playing_scene():
		return

	# Reload the extension.
	if GDExtensionManager.reload_extension(GDEXTENSION_FILEPATH) != OK:
		push_error("Failed to reload the GDExtension library!")
		return

	print("Rust library successfully built and extension reloaded.")


func rebuild_extension() -> void:
	"""
	Re-build the Rust library in a background thread and reload the extension
	once completed.
	"""

	# Short-cut: If a build is already in progress, skip.
	if background_cargo_build_process != null:
		return

	# If a scene is currently playing, skip.
	if EditorInterface.is_playing_scene():
		return

	# Check: If we have no compiled library artifact, panic.
	if compiled_library_artifact_filepath.is_empty():
		push_error("No library filepath was found in the GDExtension configuration!")
		return

	# Cache the library's last modified time for later drift detection.
	library_last_modified_time = FileAccess.get_modified_time(
		compiled_library_artifact_filepath
	)

	# Run `cargo build` on a background thread.
	background_cargo_build_process = Thread.new()
	background_cargo_build_process.start(run_cargo_build)


func resolve_cargo_executable_filepath() -> String:
	"""
	Resolve the path to the Rust Cargo executable on this operating system.

	Returns
	-------
	String
		Filepath of the Cargo executable, or `cargo` if none was found.
	"""

	# Determine the (platform-aware) name of the executable to search for.
	var executable_name: String = "cargo"
	if OS.get_name() == "Windows":
		executable_name += ".exe"

	# Iterate through possible locations for the Cargo executable.
	for environment_variable in ENVIRONMENT_VARIABLE_TO_CARGO_LOCATION_MAP:
		var cargo_binary_location: String = ENVIRONMENT_VARIABLE_TO_CARGO_LOCATION_MAP[environment_variable]
		var root_directory: String = OS.get_environment(environment_variable)

		# Short-cut: If this directory is empty, we do not need to check.
		if root_directory.is_empty():
			continue

		# Construct the full filepath for the Cargo executable.
		var cargo_executable_directory: String = root_directory.path_join(
			cargo_binary_location
		)
		var cargo_executable_filepath_candidate: String = cargo_executable_directory.path_join(
			executable_name
		)

		if FileAccess.file_exists(cargo_executable_filepath_candidate):
			return cargo_executable_filepath_candidate

	# Fall-back: Let `OS.execute()` attempt to resolve it through PATH.
	return "cargo"


func resolve_compiled_library_artifact_filepath() -> String:
	"""
	Resolve the path to the compiled/linked Rust library artifact on this
	operating system.

	Returns
	-------
	String
		Filepath to the Rust library artifact, or `` if none was found.
	"""

	# Load the GDExtension configuration file in order to read its DLL mapping.
	var configuration_file: ConfigFile = ConfigFile.new()
	if configuration_file.load(GDEXTENSION_FILEPATH) != OK:
		return ""

	# Construct parts of the library's key in the GDExtension.
	var platform: String = OS.get_name().to_lower()
	var architecture: String = Engine.get_architecture_name()
	# Note: Editor plugins should always execute in `debug` mode.
	var feature: String = "debug"

	# Construct candidate keys to search within the GDExtension.
	var candidate_keys: Array[String] = [
		"%s.%s.%s" % [platform, feature, architecture],
		"%s.%s" % [platform, feature],
		platform,
	]

	# Iterate through possible library keys in the configuration.
	for candidate_key in candidate_keys:
		if configuration_file.has_section_key("libraries", candidate_key):
			var library_location: String = configuration_file.get_value(
				"libraries", candidate_key
			)
			return ProjectSettings.globalize_path(library_location)

	return ""


func run_cargo_build() -> void:
	"""
	Run the command `cargo build`.
	"""

	# Execute `cargo build`
	var process_output_buffer: Array = []
	var process_exit_code: int = OS.execute(
		cargo_executable_filepath,
		[
			"build",
			"--manifest-path", cargo_manifest_filepath
		],
		process_output_buffer,
		true # Read `stderr`.
	)

	# Process the result once idle.
	call_deferred(
		&"process_cargo_build_outputs",
		process_exit_code,
		process_output_buffer
	)


# ===== Driver Code ============================================================


func _build() -> bool:
	"""
	Interface function called by Godot when building the game's scene.

	Returns
	-------
	bool
		Whether or not the build succeeded.
	"""

	# Let any in-progress builds finish.
	if background_cargo_build_process != null:
		background_cargo_build_process.wait_to_finish()
		background_cargo_build_process = null

	# Execute `cargo build`
	var process_output_buffer: Array = []
	var process_exit_code: int = OS.execute(
		cargo_executable_filepath,
		[
			"build",
			"--manifest-path", cargo_manifest_filepath
		],
		process_output_buffer,
		true # Read `stderr`.
	)

	# If `cargo build` failed, report `stderr` to Godot's error log.
	if process_exit_code != OK:
		push_error(
			"Cargo build failed!\n" +
			"".join(PackedStringArray(process_output_buffer))
		)
		return false

	# If the library artifact changed, reload the extension.
	if FileAccess.get_modified_time(compiled_library_artifact_filepath) != library_last_modified_time:
		if GDExtensionManager.reload_extension(GDEXTENSION_FILEPATH) != OK:
			push_error("Failed to reload the GDExtension library!")
			return false

	return true


func _enter_tree() -> void:
	"""
	Interface function called by Godot when the editor starts.
	"""

	# Load filepaths for Rust execution.
	cargo_executable_filepath = resolve_cargo_executable_filepath()
	cargo_manifest_filepath = ProjectSettings.globalize_path(
		RUST_CRATE_DIRECTORY_PATH + "/Cargo.toml"
	)
	compiled_library_artifact_filepath = resolve_compiled_library_artifact_filepath()


func _notification(what: int) -> void:
	"""
	Interface function called by Godot on all engine notification emissions.

	Parameters
	----------
	what : int
		Notification identifier emitted by the Godot game engine.
	"""

	# Rebuild the extension only on `APPLICATION_FOCUS_IN` events.
	if what == NOTIFICATION_APPLICATION_FOCUS_IN:
		rebuild_extension()


func _exit_tree() -> void:
	"""
	Interface function called by Godot when the editor closes.
	"""

	# Wait for the background process to complete before clearing it.
	if background_cargo_build_process != null:
		background_cargo_build_process.wait_to_finish()
		background_cargo_build_process = null
