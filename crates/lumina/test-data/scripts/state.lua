--!mgscr-begin
--variable,track,step,Step,1,4,2
--!mgscr-end
runs = 0
function main()
  runs = runs + 1
  g_Elements[1] = {x = -3, width = 20, tick = 0}
  g_Elements[2] = {x = 20, width = 5, tick = "10"}
  g_Elements[3] = {x = 3, width = 2, tick = 10}
  g_Elements[4] = "skipped"
  g_Elements[5] = {x = 3.9, width = 0, tick = runs * step + 10}
end
