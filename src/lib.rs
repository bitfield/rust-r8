/// Represents the state of the CPU.
#[derive(Debug)]
pub struct Cpu {
    /// Contents of the computer's memory.
    pub mem: [usize; 65536],
    /// Program counter.
    pub pc: usize,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            mem: [0; 65536],
            pc: 0,
        }
    }
}

impl Cpu {
    /// Fetches and executes the next instruction from memory.
    pub fn step(&mut self) {
        // Over to you to implement `step`!
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_correctly_initialises_cpu() {
        let cpu = Cpu::default();
        assert_eq!(cpu.pc, 0, "wrong initial PC");
        assert_eq!(*cpu.mem.first().unwrap(), 0, "wrong memory contents");
    }

    // Uncomment this test once the previous test passes!
    // #[test]
    // fn step_increments_pc() {
    //     let mut cpu = Cpu::default();
    //     cpu.step();
    //     assert_eq!(cpu.pc, 1, "wrong PC after step()");
    //     cpu.step();
    //     assert_eq!(cpu.pc, 2, "wrong PC after step()");
    // }
}
