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
    Open(u8),
    Remove(u32),
    Err(String),
    Edit { id: u32, field: EditField },
    Diff { bank_balance: f64, day: u8 },
    Graphic(u8),
}

#[derive(Debug)]
pub enum EditField {
    Value(f64),
    Category(String),
    Description(String),
    Date(u8),
}

pub struct LuaParser {
    lua: Lua,
}

impl LuaParser {

    pub fn new() -> mlua::Result<Self> {
        let lua = Lua::new();

        let modules_scripts = [
            ("transactions", include_str!("../lua_spt/transactions.lua")),
            ("navegation", include_str!("../lua_spt/navegation.lua")),
        ];

        let package: Table = lua.globals().get("package")?;
        let preload: Table = package.get("preload")?;

        for (name, source) in modules_scripts {
            let loader = lua.load(source).set_name(name).into_function()?;
            preload.set(name, loader)?;
        }

        //Por ultimo, vamos iniciar o init.lua para carregar as nossas funcoes;
        let init_lua_script = include_str!("../lua_spt/init.lua");
        lua.load(init_lua_script).set_name("init").exec()?;
        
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
            "open" => Ok(ParseCommand::Open(table.get(2)?)),
            "remove" => Ok(ParseCommand::Remove(table.get(2)?)),

            "ed" => {
                let id: u32 = table.get(2)?;

                //Basicamente captura qual parte queremos editar,
                // seja o campo de valor, categoria ou dia.
                let field_key: String = table.get(3)?;

                let field = match field_key.as_str() {
                    "v" => EditField::Value(table.get(4)?),
                    "c" => EditField::Category(table.get(4)?),
                    "d" => EditField::Description(table.get(4)?),
                    "t" => EditField::Date(table.get(4)?),
                    other => return Ok(
                        ParseCommand::Err(format!("invalid field: {}", other))),
                };

                Ok(ParseCommand::Edit { id, field })
            },

            "diff" => Ok(
                ParseCommand::Diff 
                { bank_balance: table.get(2)?, day: table.get(3)? }),

            "graphic" => Ok(ParseCommand::Graphic(table.get(2)?)),
            
            other => Ok(ParseCommand::Err(format!("Not a command! {}", other))),
        }
    }
}