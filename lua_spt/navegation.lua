-- Cria o arquivo de suporte a navegacao do nosso app;
local navegation = {}

navegation["open"] = function(args)
    local month_str = args:match("^(%d+)$")

    if not month_str then
        return { "err", "please open <month 1-12>" }
    end

    local month = tonumber(month_str)

    if not month or month < 1 or month > 12 then
        return { "err", "Month must be between 1 and 12" }
    end

    return { "open", month }
end

return navegation