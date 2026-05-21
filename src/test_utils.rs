#[cfg(test)]
pub fn buffer_to_string(buf: &ratatui::prelude::Buffer) -> String {
    let area = buf.area;
    let mut lines = Vec::new();
    for y in 0..area.height {
        let mut line = String::new();
        for x in 0..area.width {
            line.push(buf[(x, y)].symbol().chars().next().unwrap_or(' '));
        }
        lines.push(line);
    }
    lines.join("\n")
}
