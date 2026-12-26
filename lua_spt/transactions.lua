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


--Alias para editar um id especifico, ao inves de apagar;
transactions["ed"] = function(args)
    -- Extrai o ID e o resto da linha
    local id_str, rest = args:match("^(%d+)%s+(.+)$")

    if not id_str then
        return { "err", "Usage: ed <id> <v|c|d|t> <new_value>" }
    end

    --Converte o id para numero e achar ele para alterar;
    local id = tonumber(id_str)
    local field, value = rest:match("^-(%a)%s+(.+)$")

    if not field or not value then
        return { "err", "Usage: ed <id> <-v|-c|-d|-t> <new_value>" }
    end

    --Extrai o campo field para a nossa sintaxe;
    field = field:lower()

    if field == "v" then
        --Converts the value;
        local num = tonumber(value)

        if not num then return { "err", "Invalid value" } end
        return { "ed", id, "v", num }

    elseif field == "t" then
        local day = tonumber(value)
        if not day or day < 1 or day > 31 then
            return { "err", "Day must be between 1 and 31" }
        end
        return { "ed", id, "t", day }


    elseif field == "c" then
        -- Aceita "@comida" ou "comida" e remove o @ se vier
        local cat = value:gsub("^@", "")
        return { "ed", id, "c", cat }


    elseif field == "d" then
        return { "ed", id, "d", value }


    else
        return { "err", "Field must be v (value), c (category), d (desc), or t (day)" }
    end
end


transactions["diff"] = function(args)
    local bal_str, day_str = args:match("^([+-]?%d+%.?%d*)%s+(%d+)$")

    if not bal_str then
        return { "err", "Not a command! " }
    end

    local bank_balance = tonumber(bal_str)
    local day = tonumber(day_str)

    if not bank_balance then
        return { "err", "Not implements bank balance!" }
    end

    if not day or day < 1 or day > 31 then
        return { "err", "day mut be between 1 and 31!" }
    end

    return { "diff", bank_balance, day}
end

return transactions