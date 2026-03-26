<script>
    import { root } from '../state/state.svelte.js';
    import FileNode from './FileNode.svelte';
</script>

<div class='tree-root' style="display: block;">
    {#if root.files.length !== 0}
        {#each root.files as node}
            <FileNode {node} />
        {/each}
    {:else}
        <div class="empty-state" id="empty-state">
            <div class="empty-icon">🗂</div>
            <p class="empty-title">No folder open</p>
            <p class="empty-sub">Click <strong>Open Folder</strong> to get started.</p>
        </div>
        <div id="tree-root"></div>
    {/if}
</div>