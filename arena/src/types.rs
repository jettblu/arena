use std::path;

pub struct Program{
    pub name: String,
    pub file_path: path::PathBuf
}

pub trait Selection{
    fn format_name(&self) -> String;
}

impl Selection for Program{
    fn format_name(&self)->String{
        self.name.clone()
    }
}
