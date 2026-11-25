=== 1400eabe0 <no function>
=== FUN_1400ead30 1400ead30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ead30(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  undefined1 auStack_58 [48];
  tagRECT local_28;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  if (DAT_1404067e9 == '\0') {
    plVar3 = (longlong *)(param_1 + 0x6c10);
    if (*(int *)(param_1 + 0x6d2c) < 2) {
      local_28.left = 0;
      local_28.top = 0;
      local_28.right = 0;
      local_28.bottom = 0;
      GetClientRect(*(HWND *)(param_1 + 0x40),&local_28);
      lVar6 = FUN_1401916e8(plVar3,0,0);
      (**(code **)(*plVar3 + 0x318))(plVar3,(local_28.right - local_28.left) / 2);
      if ((lVar6 != 0) && (lVar7 = FUN_1401916e8(plVar3,0,1), lVar7 != 0)) {
        if (*(longlong *)(lVar6 + 0x100) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar6 + 0x100) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar5 = *(longlong *)(lVar6 + 0xf8);
        plVar3 = *(longlong **)(lVar6 + 0x100);
        if (*(longlong *)(lVar7 + 0xf8) != 0) {
          *(undefined4 *)(*(longlong *)(lVar7 + 0xf8) + 0x28) = *(undefined4 *)(lVar5 + 0x28);
          *(undefined1 *)(*(longlong *)(lVar7 + 0xf8) + 0x30) = *(undefined1 *)(lVar5 + 0x30);
          *(undefined4 *)(*(longlong *)(lVar7 + 0xf8) + 0x40) = *(undefined4 *)(lVar5 + 0x40);
          *(undefined4 *)(*(longlong *)(lVar7 + 0xf8) + 0x48) = *(undefined4 *)(lVar5 + 0x48);
        }
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar3 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
      }
    }
    else {
      (**(code **)(*plVar3 + 0x328))(plVar3,1);
    }
  }
  return;
}


