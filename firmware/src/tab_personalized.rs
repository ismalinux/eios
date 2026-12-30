// ============================================================================
// EIOS / EUF Module 3: Personalized File & Critical Partition Manager
// ============================================================================

use crate::font_sans::draw_sans;

pub struct PersonalizedState {
    pub is_admin: bool,
    pub test_mode: bool,
    pub selected_idx: usize,
    pub vmlin_exists: bool,
    pub cfrgf_exists: bool,
    pub user_app_exists: bool,
    pub user_cfg_exists: bool,
    pub status_msg: &'static str,
}

impl PersonalizedState {
    pub const fn new() -> Self {
        Self {
            is_admin: false,
            test_mode: false,
            selected_idx: 0,
            vmlin_exists: true,
            cfrgf_exists: true,
            user_app_exists: true,
            user_cfg_exists: true,
            status_msg: "Standard User: Critical files (vmlin.eti, cfrgf.ecfg) are hidden.",
        }
    }

    pub fn is_system_broken(&self) -> bool {
        !self.vmlin_exists || !self.cfrgf_exists
    }
}

pub fn render_personalized(fb: *mut u32, p: usize, w: usize, h: usize, st: &PersonalizedState) {
    draw_sans(fb, p, w, h, 290, 92, 1, if st.test_mode {
        "Environment: TEST MODE (Release build locks critical files)"
    } else {
        "Environment: RELEASE MODE (Critical files permanently protected)"
    }, 0x00FF6B00);

    draw_sans(fb, p, w, h, 290, 120, 1, if st.is_admin {
        "Privilege  : ADMINISTRATOR (Critical boot files visible)"
    } else {
        "Privilege  : STANDARD USER (Press [A] to elevate to Admin)"
    }, if st.is_admin { 0x00C92A2A } else { 0x001A1C20 });

    let items: [(&str, bool, bool); 4] = [
        ("app/custom_tool.eti   [User Application]", st.user_app_exists, false),
        ("etic/user_notes.ecfg  [User Config]", st.user_cfg_exists, false),
        ("boot/vmlin.eti        [CRITICAL KERNEL]", st.vmlin_exists, true),
        ("boot/cfrgf.ecfg       [CRITICAL CONFIG]", st.cfrgf_exists, true),
    ];

    let mut y = 160;
    for (idx, &(label, exists, is_crit)) in items.iter().enumerate() {
        if is_crit && !st.is_admin { continue; }
        if idx == st.selected_idx {
            for dy in (y - 4)..(y + 22).min(h) {
                for dx in 290..720.min(w) { unsafe { fb.add(dy * p + dx).write_volatile(0x00ECEEF2); } }
            }
        }
        draw_sans(fb, p, w, h, 298, y, 1, label, if is_crit { 0x00FF6B00 } else { 0x001A1C20 });
        draw_sans(fb, p, w, h, 630, y, 1, if exists { "[PRESENT]" } else { "[DELETED]" }, 0x005C626E);
        y += 32;
    }

    draw_sans(fb, p, w, h, 290, 305, 1, "Keys: [A] Admin | [ENTER] Next File | [X / DEL] Delete Selected", 0x005C626E);
    draw_sans(fb, p, w, h, 290, 332, 1, st.status_msg, 0x00FF6B00);
}
