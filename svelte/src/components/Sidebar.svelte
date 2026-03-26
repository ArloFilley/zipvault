<script>
  import { fmtSize } from "../state/FileNode.svelte";
    import { root } from "../state/state.svelte";
    const rowHeight = 22;
    const padding = 2000;
    
    let scrollTop = $state(0);
    let viewportHeight = $state(0);
    
    let selected = $derived(
        root.files.flatMap(f => f.allDescendants).filter(f => f.checked)
    );
    
    let start = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - padding));    
    let end = $derived(Math.min(selected.length, Math.ceil((scrollTop + viewportHeight) / rowHeight) + padding));
    
    let visible = $derived(selected.slice(start, end));
    
    let totalHeight = $derived(selected.length * rowHeight);
    let offsetY = $derived(start * rowHeight);

    const onscroll = (e) => {
        e.preventDefault();
        scrollTop = e.target.scrollTop;
    }

    const size = $derived(fmtSize(
        selected.reduce((total, file) => total += file.size, 0) 
    ));
</script>

<div class="side-panel">
    <div class="side-header">{selected.length} Files Selected for Backup</div>
    {#if selected.length === 0}
        <div class="side-empty">Select files or folders from the tree.</div>
    {:else if selected.length > padding}
        <div class="selected" bind:clientHeight={viewportHeight} style='overflow-y: scroll; height: 100%;' {onscroll}>
            <div class="selected-list" id="selected-list">
            {#each visible as file}
                <div class="sel-item" style="top: {offsetY}px;">
                    <span class="si-icon">{file.icon}</span>
                    <span class="si-name" title="{file.path}">{file.name}</span>
                    <span class="si-size">{file.size}</span>
                </div>
            {/each}
            </div>
        </div>
    {:else}
        <div class="selected-list" id="selected-list">
            {#each selected as file}
                <div class="sel-item">
                    <span class="si-icon">{file.icon}</span>
                    <span class="si-name" title="{file.path}">{file.name}</span>
                    <span class="si-size">{file.size}</span>
                </div>
            {/each}
        </div>
    {/if}
    <div class="side-footer" id="side-footer">
        <div class="sum-row"><span>Files</span><span id="sum-files">{selected.length}</span></div>
        <div class="sum-row"><span>Total size</span><span id="sum-size">{size}</span></div>
    </div>
</div>