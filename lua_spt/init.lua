--Fazendo o parse de comandos primeiro;
-- Aqui vamos implementar as sintaxes para lua atuar;


-- Funcao que converte o parse_add, feita para adicionar financas;
local function parse_add(args)
    --Com categoria;
    local val, cat, desc, day = args:match("^([+-]?%d+%.?%d*)%s+@(%S+)%s+(.-)%s+(%d+)$")

    --Se nao deu match, tenta sem categoria;
    if not val then
        val, desc, day = args:match("^([+-]?%d+%.?%d*)%s+(.-)%s+(%d+)$")
        cat = ""
    end

    if not val then
        return { "err", "Usage: add <value> [@category] <description> <day>" }
    end

    val = tonumber(val)
    day = tonumber(day)

    if not val then
        return { "err", "Not a value!" }
    end

    if day < 1 or day > 31 then
        return { "err", "day must be between 1 and 31" }
    end

    return { "add", val, cat, desc, day }
end

--Funcao principal chamada pelo rust;
function parse(input)
    input = input:match("^%s*(.-)%s*$")

    --Separa a primeira palavra (comando) das outras;
    local cmd, args = input:match("^(%S+)%s*(.*)$")

    if not cmd then
        return { "err", "Empty command!" }
    end

    if cmd == "add" then
        return parse_add(args)
    elseif cmd == "save" then
        return { "save" }       --Retorna sempre com chaves {}, se nao nem funfa;
    end

    return {"err", "not a command!"}
end