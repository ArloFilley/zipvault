<script>
    import { invoke } from '@tauri-apps/api/core'
    import { open } from '@tauri-apps/plugin-dialog';

    import { root } from "../state/state.svelte";
    import { FileNode } from '../state/FileNode.svelte';

    async function handleOpen() {
        const path = await open({ directory: true, multiple: false, title: 'Choose folder to back up' })
            .catch(error => console.error(error));

        if (path === null) return;
        root.path = path;

        const tree = await invoke('scan_directory', { path: root.path })
            .catch(error => console.error(error));

        if (tree === null) return;
        root.files = tree.map(file => new FileNode(file.name, file.path, file.children, file.size));
    }
//     checked.clear();
//     nodeIndex.clear();
//     nodeEls.clear();
//     selFileCount = 0;
//     selBytes     = 0;
    
//     document.getElementById('empty-state').style.display = 'none';
//     document.getElementById('tree-root').innerHTML = '';
    
//     try {
        
//         buildIndex(tree);
//         renderTree(tree, document.getElementById('tree-root'), 0);
        
//         const parts = rootPath.replace(/\\/g, '/').split('/');
//         document.getElementById('header-path').textContent =
//         parts[parts.length - 1] + '  (' + rootPath + ')';
        
//         document.getElementById('btn-select-all').disabled   = false;
//         document.getElementById('btn-deselect-all').disabled = false;
//         updateInfoBar();
//         updateSidePanel();
//     } catch (e) {
//         toast('Failed to scan directory: ' + e, true);
//     }
// });
</script>

<button class="btn" id="btn-open" onclick={() => handleOpen()}>📂 Open Folder</button>