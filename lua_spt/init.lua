function parse(input)
    input = input:match("^%s*(.-)%s*$")

    -- Troca de mes: cmth 5
    local m = input:match("^cmth%s+(%d+)$")

    if m then
        m = tonumber(m)
        if m >= 1 and m <= 12 then
            return { "cmth", m }
        end
    end

    return { "err", " Invalid month! (1-12)" }
end