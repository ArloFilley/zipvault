const iconMap = {
    pdf:'📄', doc:'📝', docx:'📝', txt:'📄', md:'📄', rtf:'📄',
    xls:'📊', xlsx:'📊', csv:'📊', ods:'📊',
    ppt:'📑', pptx:'📑',
    jpg:'🖼', jpeg:'🖼', png:'🖼', gif:'🖼', svg:'🖼', webp:'🖼', bmp:'🖼',
    mp3:'🎵', wav:'🎵', flac:'🎵', ogg:'🎵', m4a:'🎵',
    mp4:'🎬', mov:'🎬', avi:'🎬', mkv:'🎬',
    zip:'🗜', tar:'🗜', gz:'🗜', rar:'🗜', '7z':'🗜',
    js:'⚙', ts:'⚙', py:'🐍', rs:'🦀', html:'🌐', css:'🎨',
    json:'📋', xml:'📋', yaml:'📋', yml:'📋', toml:'📋',
}

export class FileNode {
    name = $state('');
    path = $state('');
    checked = $state(false);
    expanded = $state(false);
    /** @type {FileNode[]} */
    children = $state([]);
    size = $state();

    /** @typedef FileData
     * @property name {String}
     * @property path {String}
     * @property [children] {FileData[]}
     * @property [size] {number}

    */
    
    /**
     * @param {String} name 
     * @param {String} path 
     * @param {FileData[]} [children]
     * @param {Number} [size]
     */
    constructor(name, path, children = null, size = null) {
        this.name = name;
        this.path = path;
        this.children = null;
        this.size = size;

        if (children !== null) 
            this.children = children.map(child => new FileNode(child.name, child.path, child.children, child.size));
    }
    
    get isDir() {
        return this.children !== null;
    }

    get icon() {
        if (this.isDir) return '📁';
        const extension = this.name.split('.').pop().toLowerCase();
        return iconMap[extension] || '📄';
    }

    get allDescendants() {
        if (this.children !== null)
            return this.children.flatMap(child => child.allDescendants)

        return [this]
    }
    
    toggle() {
        this.checked = !this.checked;
        if (this.children !== null) 
            this.children.forEach(child => child.toggle());
    }

    toggleOn() {
        this.checked = true;
        if (this.children !== null) 
            this.children.forEach(child => child.toggleOn());
    }

    toggleOff() {
        this.checked = false;
        if (this.children !== null) 
            this.children.forEach(child => child.toggleOff());
    }
    
    expand() {
        this.expanded = !this.expanded;
    }
}

export function fmtSize(bytes) {
    if (bytes == null) return '';
    if (bytes < 1024)          return bytes + ' B';
    if (bytes < 1_048_576)     return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1_073_741_824) return (bytes / 1_048_576).toFixed(1) + ' MB';
    return (bytes / 1_073_741_824).toFixed(2) + ' GB';
}