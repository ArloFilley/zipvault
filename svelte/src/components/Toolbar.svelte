<script>
    import { deselectAll, selectAll, root } from "../state/state.svelte";
    import ZipButton from "./ZipButton.svelte";

    let excludeString = $state('');
    let excludePatterns = $derived(
        excludeString.split(',')
            .map(s => s.trim())
            .filter(Boolean)
    )
    let disabled = $derived(root.path === null)
</script>

<div class="toolbar" id="toolbar">
    <button class="btn" id="btn-select-all" onclick={() => selectAll()} {disabled}>Select All</button>
    <button class="btn" id="btn-deselect-all" onclick={() => deselectAll()} {disabled}>Deselect All</button>
    <div class="toolbar-sep"></div>
    
    <div class="toolbar-label">Exclude patterns:</div>
    <input
        class="pattern-input"
        id="pattern-input"
        type="text"
        placeholder="*.tmp, .git, node_modules, Thumbs.db, .DS_Store, *.o, .env, target"
        title="Comma-separated glob patterns to exclude"
        contenteditable=true
        bind:textContent={excludeString}
    />
    
    <div class="toolbar-sep"></div>
    <div class="sel-info" id="sel-info">—</div>
    <ZipButton {excludePatterns}/>
</div>