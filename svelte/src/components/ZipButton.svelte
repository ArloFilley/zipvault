<script>
    import { invoke } from "@tauri-apps/api/core";
    import { save } from "@tauri-apps/plugin-dialog";

    import { root } from "../state/state.svelte";
    let { excludePatterns } = $props();

    const selected = $derived(
        root.files.flatMap(file => file.allDescendants)
            .filter(file => file.checked)
    );

    const paths = $derived(selected.map(file => file.path));

    async function handleCreateZip() {
        if (selected.length === 0) return;
    
        const dirParts = root.path.replace(/\\/g, '/').split('/');
        const defaultName = await invoke('default_zip_name', { folderName: dirParts[dirParts.length - 1] });

        const zipPath = await save({
            title: 'Save backup ZIP',
            defaultPath: defaultName,
            filters: [{ name: 'ZIP archive', extensions: ['zip'] }],
        })
        .catch(error => console.error('Save dialog error: ' + error))
        // .catch(error => toast('Save dialog error: ' + error, true))
        if (zipPath === null) return;

        await invoke('create_zip', {
            request: {
                root_path: root.path,
                selected_paths: paths,
                output_path: zipPath,
                exclude_patterns: excludePatterns,
            }
        })
        .catch(error => console.error('Save dialog error: ' + error))
    }

    let disabled = $derived(root.path === null)
</script>

<button class="btn btn-primary" id="btn-zip" onclick={() => handleCreateZip()} {disabled}>⬇ Create ZIP</button>