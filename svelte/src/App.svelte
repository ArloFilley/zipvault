<script>
    import FileTree from "./components/FileTree.svelte";
    import Header from "./components/Header.svelte";
    import Sidebar from "./components/Sidebar.svelte";
    import Toolbar from "./components/Toolbar.svelte";
</script>

<Header />
<Toolbar />
<div class="main">
    <div class='tree-panel' id="tree-panel"><FileTree /></div>
    <Sidebar />

    <!-- ─── Progress overlay ────────────────────────────────────────────────────── -->
    <div class="overlay" id="overlay">
        <div class="progress-box">
            <div class="progress-title">Creating ZIP…</div>
            <div class="progress-bar-wrap"><div class="progress-bar" id="progress-bar"></div></div>
            <div class="progress-status" id="progress-status">Preparing…</div>
        </div>
    </div>

    <!-- ─── Toast ───────────────────────────────────────────────────────────────── -->
    <div class="toast" id="toast"></div>
</div>
