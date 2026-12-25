--Colocar os nossos comandos personalizados em lua por aqui;

local transactions = {}

transactions["add"] = function(args)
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

transactions["save"] = function(args)
    if args ~= "" then
        return { "err", "Usage: save pls!" }
    end

    return { "save" }
end


transactions["remove"] = function(args)
    local id_remove = args:match("^(%d+)$")

    if not id_remove then
        return { "err", "this is not a id!" }
    end

    local id = tonumber(id_remove)

    if not id or id < 1 then
        return { "err", "this is not a id or id < 1!" }
    end

    return { "remove", id }
end

--Alias para remover um id!
transactions["rm"] = transactions["remove"]

return transactions