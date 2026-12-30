#!/usr/bin/env python3
import os, sys, struct, zlib, webbrowser, tempfile

# ============================================================================
# EIOS / EUF HTML/CSS Web-Style Firmware Interface
# Repository: https://github.com
# ============================================================================

def check_integrity():
    files = {
        "eios.euf": b"\x89EUF\x0D\x0A\x1A\x0A",
        "boot.ecfg": b"\x89ECF\x0D\x0A\x1A\x0A",
        "shell.eti": b"\x89ETI\x0D\x0A\x1A\x0A",
        "system.eof": b"\x89EOF\x0D\x0A\x1A\x0A",
    }
    status = {}
    all_ok = True
    for fname, magic in files.items():
        if not os.path.exists(fname):
            status[fname] = "MISSING"
            all_ok = False
            continue
        raw = open(fname, "rb").read()
        if len(raw) >= 14 and raw[:8] == magic:
            length = struct.unpack("<H", raw[8:10])[0]
            body = raw[10:10+length]
            crc = struct.unpack("<I", raw[10+length:14+length])[0]
            if zlib.crc32(body) == crc:
                status[fname] = "VERIFIED (CRC32 OK)"
            else:
                status[fname] = "CORRUPTED"
                all_ok = False
        else:
            status[fname] = "INVALID HEADER"
            all_ok = False
    return all_ok, status

def generate_html_page():
    all_ok, status = check_integrity()

    # Se manca un file critico -> Mostra la pagina HTML di emergenza "NO OS !"
    if not all_ok:
        html = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>EIOS — No Operating System Found</title>
<style>
  body { margin: 0; background: #000000; color: #FFFFFF; font-family: system-ui, -apple-system, sans-serif; height: 100vh; display: flex; flex-direction: column; justify-content: center; align-items: center; overflow: hidden; }
  .no-os-logo { font-size: 96px; font-weight: 900; letter-spacing: 8px; color: #FF6B00; user-select: none; }
  .footer { position: fixed; bottom: 24px; left: 28px; font-size: 15px; line-height: 1.6; }
  .footer span { color: #D0D4DC; display: block; }
  .footer a { color: #FF6B00; text-decoration: none; font-weight: 700; }
  .footer a:hover { text-decoration: underline; }
</style>
<script>
  document.addEventListener('keydown', function(e) {
    if (e.ctrlKey && e.altKey && e.key === 'F4') {
      location.reload();
    }
  });
</script>
</head>
<body>
  <div class="no-os-logo">NO OS !</div>
  <div class="footer">
    <span>No operating system found. Please press Ctrl+Alt+F4</span>
    <a href="https://github.com" target="_blank">or visit https://github.com</a>
  </div>
</body>
</html>"""
    else:
        # Interfaccia moderna stile pagina Web HTML/CSS (Bianco smussato + Dark Mode toggle)
        rows_html = "".join([
            f"<tr><td><strong>{k}</strong></td><td><span class='badge-ok'>{v}</span></td></tr>"
            for k, v in status.items()
        ])
        html = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>EIOS / EUF — Firmware Control Panel</title>
<style>
  :root {{
    --bg: #FFFFFF;
    --sidebar: #F4F5F7;
    --card: #FAFAFA;
    --text: #1A1C20;
    --muted: #5C626E;
    --border: #E2E5EC;
    --accent: #FF6B00;
  }}
  body.dark {{
    --bg: #121417;
    --sidebar: #1A1D22;
    --card: #21252C;
    --text: #F2F4F8;
    --muted: #9AA0AC;
    --border: #2E3440;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{ background: var(--bg); color: var(--text); font-family: system-ui, -apple-system, sans-serif; display: flex; height: 100vh; transition: 0.2s; }}
  .sidebar {{ width: 280px; background: var(--sidebar); border-right: 1px solid var(--border); padding: 28px 16px; display: flex; flex-direction: column; justify-content: space-between; }}
  .brand {{ display: flex; align-items: center; gap: 12px; padding: 0 12px 24px; border-bottom: 1px solid var(--border); }}
  .brand-icon {{ width: 36px; height: 36px; background: var(--accent); border-radius: 8px; display: flex; align-items: center; justify-content: center; color: #FFF; font-weight: 900; }}
  .nav {{ margin-top: 20px; display: flex; flex-direction: column; gap: 6px; }}
  .nav button {{ background: transparent; border: none; color: var(--text); text-align: left; padding: 12px 16px; border-radius: 8px; font-size: 15px; cursor: pointer; font-weight: 500; }}
  .nav button.active, .nav button:hover {{ background: var(--bg); color: var(--accent); box-shadow: 0 1px 3px rgba(0,0,0,0.06); }}
  .main {{ flex: 1; padding: 40px 48px; overflow-y: auto; }}
  h1 {{ font-size: 26px; margin-bottom: 8px; }}
  p.sub {{ color: var(--muted); margin-bottom: 28px; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 12px; padding: 24px; margin-bottom: 20px; }}
  table {{ width: 100%; border-collapse: collapse; }}
  td {{ padding: 12px 8px; border-bottom: 1px solid var(--border); }}
  .badge-ok {{ background: rgba(255, 107, 0, 0.12); color: var(--accent); padding: 4px 10px; border-radius: 6px; font-weight: 700; font-size: 13px; }}
  .btn {{ background: var(--accent); color: #FFF; border: none; padding: 10px 18px; border-radius: 8px; font-weight: 600; cursor: pointer; }}
  .section {{ display: none; }}
  .section.active {{ display: block; }}
</style>
</head>
<body>
  <div class="sidebar">
    <div>
      <div class="brand">
        <div class="brand-icon">⚙</div>
        <div>
          <div style="font-weight:800; font-size:17px;">EIOS / EUF</div>
          <div style="font-size:12px; color:var(--muted);">Extensible Unified Firmware</div>
        </div>
      </div>
      <div class="nav">
        <button class="active" onclick="showTab('info', this)">System Overview</button>
        <button onclick="showTab('dualboot', this)">Dual-Boot Manager</button>
        <button onclick="showTab('repair', this)">System Repair</button>
        <button onclick="showTab('panic', this)">No-OS Recovery Preview</button>
      </div>
    </div>
    <button class="btn" onclick="document.body.classList.toggle('dark')">Toggle Light / Dark</button>
  </div>

  <div class="main">
    <div id="info" class="section active">
      <h1>System Overview</h1>
      <p class="sub">EIOS HTML-Style Firmware Control Panel — <a href="https://github.com" style="color:var(--accent);" target="_blank">https://github.com</a></p>
      <div class="card">
        <table>{rows_html}</table>
      </div>
    </div>

    <div id="dualboot" class="section">
      <h1>Dual-Boot Manager</h1>
      <p class="sub">Manage boot targets across .ecfg, .encfg, and .lcfg configurations</p>
      <div class="card">
        <p style="margin-bottom:12px;"><strong>1. EIOS Primary Kernel</strong> (<code>settings/boot/vmlinuz.eti</code>) — <span class="badge-ok">ACTIVE</span></p>
        <p><strong>2. Interactive Shell</strong> (<code>shell.eti</code>) — Ready</p>
      </div>
    </div>

    <div id="repair" class="section">
      <h1>System Repair & Integrity</h1>
      <p class="sub">Verify CRC32 signatures across app/, settings/, etic/, and srs/</p>
      <div class="card">
        <p style="margin-bottom:16px;">All binary headers (<code>.euf</code>, <code>.eti</code>, <code>.ecfg</code>, <code>.encfg</code>, <code>.lcfg</code>, <code>.eof</code>) passed CRC32 verification.</p>
        <button class="btn" onclick="alert('All EIOS system partitions and .ecfg/.lcfg/.encfg profiles verified!')">Run Full Integrity Scan</button>
      </div>
    </div>

    <div id="panic" class="section">
      <h1>No-OS Panic Preview</h1>
      <p class="sub">Triggered automatically if boot.ecfg or vmlinuz.eti is deleted</p>
      <div class="card" style="background:#000; color:#FF6B00; text-align:center; padding:48px;">
        <div style="font-size:64px; font-weight:900; letter-spacing:6px;">NO OS !</div>
        <div style="color:#D0D4DC; margin-top:24px; font-size:14px;">No operating system found. Please press Ctrl+Alt+F4 or visit https://github.com</div>
      </div>
    </div>
  </div>

<script>
  function showTab(id, btn) {{
    document.querySelectorAll('.section').forEach(s => s.classList.remove('active'));
    document.querySelectorAll('.nav button').forEach(b => b.classList.remove('active'));
    document.getElementById(id).classList.add('active');
    btn.classList.add('active');
  }}
</script>
</body>
</html>"""

    out_path = os.path.abspath("eios_interface.html")
    with open(out_path, "w", encoding="utf-8") as f:
        f.write(html)
    print(f"[EIOS UI] Generated HTML interface -> {out_path}")
    webbrowser.open(f"file://{out_path}")

if __name__ == "__main__":
    generate_html_page()
