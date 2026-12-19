-- KaKa companion script for Cheat Engine (protocol 1). KaKa generated the
-- KAKA = {...} block above; this part never changes. It does three things:
--   1. attaches Cheat Engine to the running game (first name in
--      KAKA.candidates that is running),
--   2. loads your table (KAKA.table). Cheat Engine asks again before it runs
--      that table's own Lua script,
--   3. every 0.5 s writes the table's entries (name, on/off, value) to
--      KAKA.dir/state.tsv and applies the switches and values KaKa wrote to
--      KAKA.dir/commands.tsv. Text from those files is never run as code.
-- It also hides Cheat Engine's own application window, which Wine shows as
-- an empty white window (the main window is a different one).
local PROTOCOL = 'KAKA-CE 1'
local MAX_ERRORS = 20
local last_seq = 0
local errors = {}
local attached = ''

local function file(name)
  return KAKA.dir .. KAKA.sep .. name
end

local function clean(value)
  if value == nil then
    return ''
  end
  return (tostring(value):gsub('[\t\r\n]', ' '))
end

local function fail(seq, message)
  errors[#errors + 1] = { seq, clean(message) }
  if #errors > MAX_ERRORS then
    table.remove(errors, 1)
  end
end

local function attach()
  for _, name in ipairs(KAKA.candidates) do
    local pid = getProcessIDFromProcessName(name)
    if pid ~= nil and pid ~= 0 then
      openProcess(pid)
      attached = name
      return
    end
  end
end

-- Switches a record on or off. Some entries switch themselves off again
-- right after they ran (one-shot actions), so reading Active back proves
-- nothing: a failure is what Cheat Engine reports to OnActivationFailure.
-- The table's own handler keeps working and is put back afterwards.
local function switch(seq, record, want)
  local failure = nil
  local own = nil
  local hooked = false
  if want then
    hooked = pcall(function()
      own = record.OnActivationFailure
      record.OnActivationFailure = function(r, reason, text)
        failure = text or tostring(reason)
        if own ~= nil then
          return own(r, reason, text)
        end
        return false
      end
    end)
  end
  record.Active = want
  if hooked then
    record.OnActivationFailure = own
  end
  if failure ~= nil then
    fail(seq, 'could not switch on: ' .. failure)
  end
end

local function apply(line)
  -- Validate the entire frame before acknowledging it or looking up a record.
  local seq, verb, id = line:match('^(%d+)\t(%a+)\t(%d+)\r?$')
  local arg
  if verb ~= 'on' and verb ~= 'off' then
    seq, verb, id, arg = line:match('^(%d+)\t(set)\t(%d+)\t([^\t\r]*)\r?$')
  end
  seq = tonumber(seq)
  if seq == nil or seq <= last_seq or seq > 9007199254740991 or tonumber(id) > 4294967295 then
    return
  end
  last_seq = seq
  local record = getAddressList().getMemoryRecordByID(tonumber(id))
  if record == nil then
    return fail(seq, 'no entry ' .. id)
  end
  if verb == 'on' or verb == 'off' then
    switch(seq, record, verb == 'on')
  else
    record.Value = arg
  end
end

local function read_commands()
  local f = io.open(file('commands.tsv'), 'rb')
  if f == nil then
    return
  end
  local data = f:read('a')
  f:close()
  -- Only complete lines: KaKa may be appending right now.
  for line in data:gmatch('([^\n]*)\n') do
    local ok, message = pcall(apply, line)
    if not ok then
      fail(last_seq, message)
    end
  end
end

local function write_state()
  local tmp = file('state.tmp')
  -- Binary mode: text mode on Windows would write \r\n.
  local f = io.open(tmp, 'wb')
  if f == nil then
    return
  end
  f:write(PROTOCOL, '\n')
  f:write('attached\t', getOpenedProcessID(), '\t', clean(attached), '\n')
  f:write('ack\t', last_seq, '\n')
  local list = getAddressList()
  for i = 0, list.Count - 1 do
    local r = list[i]
    local parent = -1
    if r.Parent ~= nil then
      parent = r.Parent.ID
    end
    f:write('rec\t', r.ID, '\t', parent, '\t', r.Type, '\t', r.Active and 1 or 0, '\t',
      r.IsGroupHeader and 1 or 0, '\t', clean(r.Value), '\t', clean(r.Description), '\n')
    for d = 0, r.DropDownCount - 1 do
      f:write('opt\t', r.ID, '\t', clean(r.DropDownValue[d]), '\t',
        clean(r.DropDownDescription[d]), '\n')
    end
  end
  for _, e in ipairs(errors) do
    f:write('err\t', e[1], '\t', e[2], '\n')
  end
  f:write('END\n')
  f:close()
  -- Windows rename does not replace an existing file.
  os.remove(file('state.tsv'))
  os.rename(tmp, file('state.tsv'))
end

-- user32 functions as Cheat Engine itself can call them. Under Wine,
-- Cheat Engine cannot look up its own exports, so a function is looked up
-- in the game (same Wine prefix, same user32.dll) and used only if the same
-- 64 code bytes sit at that address in Cheat Engine too. Found addresses are
-- kept; a missing one is looked up again on the next tick (the game's
-- symbols load a moment after attaching).
local user32 = {}

local function same_code(address)
  local there = readBytes(address, 64, true)
  local here = readBytesLocal(address, 64, true)
  if type(there) ~= 'table' or type(here) ~= 'table' or #there ~= 64 or #here ~= 64 then
    return false
  end
  for i = 1, 64 do
    if there[i] ~= here[i] then
      return false
    end
  end
  return true
end

local function native(name)
  if user32[name] == nil then
    local address = getAddressSafe('user32.' .. name, true)
    if address == nil and getOpenedProcessID() ~= 0 then
      local there = getAddressSafe('user32.' .. name)
      if there ~= nil and same_code(there) then
        address = there
      end
    end
    user32[name] = address
  end
  return user32[name]
end

-- Cheat Engine's application window (the one behind its taskbar button)
-- has no content; under Wine it appears as a blank white window. It is a
-- top-level window of this process titled like the application, and not
-- the main form. Closing it would end Cheat Engine, so it is hidden.
local GW_HWNDFIRST, GW_HWNDNEXT, SW_HIDE = 0, 2, 0
local function hide_blank_window()
  local show = native('ShowWindow')
  local visible = native('IsWindowVisible')
  if show == nil or visible == nil then
    return
  end
  local main = getMainForm().Handle
  local me = getCheatEngineProcessID()
  local title = getApplication().Title
  local hwnd = getWindow(main, GW_HWNDFIRST)
  while hwnd ~= nil and hwnd ~= 0 do
    if hwnd ~= main and getWindowProcessID(hwnd) == me
        and getWindowCaption(hwnd) == title
        and executeCodeLocalEx(visible, hwnd) ~= 0 then
      executeCodeLocalEx(show, hwnd, SW_HIDE)
    end
    hwnd = getWindow(hwnd, GW_HWNDNEXT)
  end
end

local function tick()
  -- Cosmetic: a failure here must never stop the companion.
  pcall(hide_blank_window)
  local ok, message = pcall(function()
    if getOpenedProcessID() == 0 then
      attach()
    end
    read_commands()
    write_state()
  end)
  if not ok then
    fail(last_seq, message)
  end
end

-- Start after Cheat Engine has finished loading this companion table.
createTimer(100, function()
  -- Attach before loading: with a table loaded, opening a process asks
  -- "Keep the current address list/code list?".
  attach()
  -- As if the table had been opened directly: its folder is searched for .lua files.
  package.path = package.path .. ';' .. KAKA.table_dir .. KAKA.sep .. '?.lua'
  loadTable(KAKA.table, false)
  -- Ctrl+S must save your table, not this generated companion.
  local save = getMainForm().findComponentByName('SaveDialog1')
  if save ~= nil then
    save.FileName = KAKA.table
  end
  local timer = createTimer(nil)
  timer.Interval = 500
  timer.OnTimer = tick
  tick()
end)
