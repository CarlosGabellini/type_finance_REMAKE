use mlua::{Function, Lua, Table};


//Basicamente esse arquivo aqui serve para a interpretacao em lua! Vamos criar
// todos os nossos comandos a partir daqui agora! e depois conectar com lua.

#[derive(Debug)]
pub enum ParseCommand {
    Add {
        value: f64,
        category: String,
        date: u8,
        description: String,
    },

    Save,
    Err(String),
}

pub struct LuaParser {
    lua: Lua,
}

impl LuaParser {

    pub fn new() -> mlua::Result<Self> {
        let lua = Lua::new();

        //include_str! basicamente embute no binario isso daqui;
        let script = include_str!("../lua_spt/init.lua");
        lua.load(script).exec()?;

        Ok( Self { lua })
    }

    pub fn parse(&self, input: &str) -> ParseCommand {
        match self.try_parse(input) {
            Ok(cmd) => cmd,
            Err(error) => ParseCommand::Err(format!("Lua returns an error! {}", error)),
        }
    }

    fn try_parse(&self, input: &str) -> mlua::Result<ParseCommand> {
        let globals = self.lua.globals();
        let parse_fn: Function = globals.get("parse")?;

        //Executa o local res = parse(input)
        let table: Table = parse_fn.call(input)?;

        //Indices comecam em 1 dessa vez;
        let cmd_name: String = table.get(1)?;

        match cmd_name.as_str() {
            "add" => Ok(ParseCommand::Add 
                {
                    //TEM QUE SER NA EXATA ORDEM! SE NAO ISSO DA ERRADO!
                    // ISSO QUASE ME FUDEU!
                    value: table.get(2)?, 
                    category: table.get(3)?, 
                    description: table.get(4)?, 
                    date: table.get(5)?, 
                }),

            "err" => Ok(ParseCommand::Err(table.get(2)?)),
            "save" => Ok(ParseCommand::Save),
            other => Ok(ParseCommand::Err(format!("Not a command!"))),
        }
    }
}