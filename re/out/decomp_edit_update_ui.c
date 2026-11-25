=== 1400dd430 <no function>
=== 1400dd4e0 <no function>
=== FUN_1400dd580 1400dd580

void FUN_1400dd580(longlong param_1,undefined8 *param_2)

{
  code *UNRECOVERED_JUMPTABLE;
  UINT format;
  BOOL BVar1;
  undefined8 uVar2;
  
  UNRECOVERED_JUMPTABLE = *(code **)*param_2;
  format = RegisterClipboardFormatW(L"Margrete.ChuniChart.mgxc");
  BVar1 = IsClipboardFormatAvailable(format);
  if (((BVar1 == 0) || (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) != '\0')) ||
     (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x138) != '\0')) {
    uVar2 = 0;
  }
  else {
    uVar2 = 1;
  }
                    /* WARNING: Could not recover jumptable at 0x0001400dd5e8. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (*UNRECOVERED_JUMPTABLE)(param_2,uVar2);
  return;
}


