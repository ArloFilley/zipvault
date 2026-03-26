export const root = $state({ path: null, files: [] });

export function deselectAll() {
    root.files.forEach(file => file.toggleOff());
}

export function selectAll() {
    root.files.forEach(file => file.toggleOn());
}