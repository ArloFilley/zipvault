<script>
  import { fmtSize } from '../state/FileNode.svelte';
    import FileNode from './FileNode.svelte';
    
    let { node, depth = 0 } = $props();
    const fileSize = $derived(fmtSize(node.size));
</script>

<style>
    .file-node {
        padding-left: calc(var(--depth) * 16px);
    }
</style>

<div class='file-node {node.isDir ? 'is-dir' : ''}' style='--depth: {depth}'>
    {#if node.isDir}
        <button onclick={() => node.expand()} class='expand-btn'>
            {node.expanded ? '▼' : '▶'}
        </button>
    {:else}
        <button class='expand-btn' title= ' '></button>
    {/if}

    <label class='cb-wrap'>
        <input type='checkbox' bind:checked={node.checked} onclick={() => node.toggle()} />
        <div class='cb-box'>✓</div>
    </label>

    <span class='file-icon'>{node.icon}</span>
    <span class='file-name {node.isDir ? 'isdir' : ''}'>
        {node.name}
    </span>

    {#if !node.isDir && node.size !== null}
        <span class='file-size'>{fileSize}</span>
    {/if}
</div>

{#if node.expanded}
    {#each node.children as child}
        <FileNode node={child} depth={depth + 1}/>
    {/each}
{/if}