<script>
    const overlay = document.getElementById('overlay');
    const bar     = document.getElementById('progress-bar');
    const status  = document.getElementById('progress-status');
    overlay.classList.add('visible');
    bar.style.width    = '15%';
    status.textContent = 'Handing off to Rust backend…';
    bar.style.width    = '45%';
    status.textContent = 'Collecting & compressing files…';

    
    .catch(error => { 
        console.log(error); 
        // toast('ZIP failed: ' + e, true);
        overlay.classList.remove('visible');
    });

    bar.style.width    = '100%';
    status.textContent = 'Done!';
    setTimeout(() => {
        overlay.classList.remove('visible');
        toast(`✓ ${result.files_zipped} files → ${fmtSize(result.zip_size)}`);
    }, 350);
</script>