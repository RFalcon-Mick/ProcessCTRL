use anyhow::Result;
use crate::model::process::IoClass;

pub fn set_nice(pid: i32, nice: i32) -> Result<()> {
    let nice = nice.clamp(-20, 19);
    let ret = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as u32, nice) };
    if ret < 0 {
        anyhow::bail!("setpriority failed: {}", std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn set_ioprio(pid: i32, class: &IoClass) -> Result<()> {
    let class_num = class.class_num();
    let level = class.level() as i32;
    let ioprio = (class_num << 13) | level;

    let ret = unsafe {
        libc::syscall(
            libc::SYS_ioprio_set,
            1i32, // IOPRIO_WHO_PROCESS
            pid,
            ioprio,
        )
    };

    if ret < 0 {
        anyhow::bail!("ioprio_set failed: {}", std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn send_signal(pid: i32, signal: i32) -> Result<()> {
    let ret = unsafe { libc::kill(pid, signal) };
    if ret < 0 {
        anyhow::bail!("kill failed: {}", std::io::Error::last_os_error());
    }
    Ok(())
}
