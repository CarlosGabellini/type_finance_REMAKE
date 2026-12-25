--Fazendo o parse de comandos primeiro;
-- Aqui vamos implementar as sintaxes para lua atuar;

local registry = {}

local function register(mod_name)
    local mod = require(mod_name)

    for cmd_name, handler in pairs(mod) do
        registry[cmd_name] = handler
    end
end

--Fazendo os modulos nessa linha aqui;
register("transactions")
register("navegation")

function parse(input)
    local cmd_name, rest = input:match("^%s*(%S+)%s*(.*)$")
    if not cmd_name then
        return { "err", "empty command!" }
    end

    local handler = registry[cmd_name]
    if not handler then
        return { "err", "Unknown command: " .. cmd_name }
    end

    return handler(rest)
end