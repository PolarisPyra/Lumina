=== FUN_1400dda10 1400dda10

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400dda10(longlong param_1,int param_2,undefined8 param_3,undefined8 param_4)

{
  longlong lVar1;
  double dVar2;
  char cVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong lVar7;
  int iVar8;
  double dVar9;
  int local_res8;
  undefined8 uVar10;
  int iStack_7c;
  int local_78;
  int iStack_74;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  int local_30;
  
  lVar7 = 0;
  uVar10 = 0;
  iVar8 = 0x78;
  lVar1 = *(longlong *)(param_1 + 0x110);
  if ((lVar1 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
LAB_1400ddb56:
    iStack_74 = 0;
    local_78 = 0;
    iStack_7c = 0;
  }
  else {
    local_38 = 0;
    local_30 = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_48 = 0;
    uStack_40 = 0;
    cVar3 = FUN_14001b080(param_1 + 0x108,lVar1,&local_68,param_4,0);
    if (cVar3 == '\0') goto LAB_1400ddb56;
    iVar5 = *(int *)(lVar1 + 0x48);
    dVar2 = (double)local_30 * _DAT_140398688;
    dVar9 = (double)*(int *)(lVar1 + 0x44);
    if ((double)*(int *)(lVar1 + 0x44) <= dVar2) {
      dVar9 = dVar2;
    }
    iStack_7c = (int)(dVar9 + (double)local_30);
    if (iVar5 == 1) {
      iVar4 = 0xf0;
    }
    else if (iVar5 == 2) {
      iVar4 = 0xa0;
    }
    else if (iVar5 == 3) {
      iVar4 = 0x78;
    }
    else if (iVar5 == 4) {
      iVar4 = 0x60;
    }
    else if (iVar5 == 5) {
      iVar4 = 0x30;
    }
    else if (iVar5 == 6) {
      iVar4 = 0x18;
    }
    else if (iVar5 == 7) {
      iVar4 = 0xc;
    }
    else if (iVar5 == 8) {
      iVar4 = 6;
    }
    else {
      iVar4 = 0x1e0;
      if (8 < iVar5) {
        iVar4 = 3;
      }
    }
    iStack_74 = ((iStack_7c - iVar4) - (int)local_38) - local_30;
    local_78 = local_30;
  }
  switch(param_2) {
  case 0:
    if ((lVar1 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
LAB_1400ddc16:
      iVar4 = 0xf0;
    }
    else {
      iVar5 = *(int *)(lVar1 + 0x48);
      if (iVar5 == 1) {
        iVar4 = 0x78;
      }
      else if (iVar5 == 2) {
        iVar4 = 0x50;
      }
      else if (iVar5 == 3) {
        iVar4 = 0x3c;
      }
      else if (iVar5 == 4) {
        iVar4 = 0x30;
      }
      else if (iVar5 == 5) {
        iVar4 = 0x18;
      }
      else if (iVar5 == 6) {
        iVar4 = 0xc;
      }
      else if (iVar5 == 7) {
        iVar4 = 6;
      }
      else if (iVar5 == 8) {
        iVar4 = 3;
      }
      else {
        iVar4 = 1;
        if (iVar5 < 9) goto LAB_1400ddc16;
      }
    }
    if (0 < iStack_74 - iVar4) {
      if ((lVar1 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
        iVar8 = 0xf0;
      }
      else {
        iVar5 = *(int *)(lVar1 + 0x48);
        if (iVar5 != 1) {
          if (iVar5 == 2) {
            iStack_74 = iStack_74 + -0x50;
          }
          else if (iVar5 == 3) {
            iStack_74 = iStack_74 + -0x3c;
          }
          else if (iVar5 == 4) {
            iStack_74 = iStack_74 + -0x30;
          }
          else if (iVar5 == 5) {
            iStack_74 = iStack_74 + -0x18;
          }
          else if (iVar5 == 6) {
            iStack_74 = iStack_74 + -0xc;
          }
          else if (iVar5 == 7) {
            iStack_74 = iStack_74 + -6;
          }
          else if (iVar5 == 8) {
            iStack_74 = iStack_74 + -3;
          }
          else {
            iVar8 = 0xf0;
            if (8 < iVar5) {
              iVar8 = 1;
            }
            iStack_74 = iStack_74 - iVar8;
          }
          goto switchD_1400ddb85_default;
        }
      }
      iStack_74 = iStack_74 - iVar8;
      goto switchD_1400ddb85_default;
    }
    break;
  case 1:
    if ((lVar1 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
      iVar5 = 0xf0;
    }
    else {
      iVar4 = *(int *)(lVar1 + 0x48);
      if (iVar4 == 1) {
        iVar5 = 0x78;
      }
      else if (iVar4 == 2) {
        iVar5 = 0x50;
      }
      else if (iVar4 == 3) {
        iVar5 = 0x3c;
      }
      else if (iVar4 == 4) {
        iVar5 = 0x30;
      }
      else if (iVar4 == 5) {
        iVar5 = 0x18;
      }
      else if (iVar4 == 6) {
        iVar5 = 0xc;
      }
      else if (iVar4 == 7) {
        iVar5 = 6;
      }
      else if (iVar4 == 8) {
        iVar5 = 3;
      }
      else {
        iVar5 = 0xf0;
        if (8 < iVar4) {
          iVar5 = 1;
        }
      }
    }
    if (iVar5 + iStack_74 < iStack_7c) {
      if ((lVar1 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
        iVar8 = 0xf0;
      }
      else {
        iVar5 = *(int *)(lVar1 + 0x48);
        if (iVar5 != 1) {
          if (iVar5 == 2) {
            iStack_74 = iStack_74 + 0x50;
          }
          else if (iVar5 == 3) {
            iStack_74 = iStack_74 + 0x3c;
          }
          else if (iVar5 == 4) {
            iStack_74 = iStack_74 + 0x30;
          }
          else if (iVar5 == 5) {
            iStack_74 = iStack_74 + 0x18;
          }
          else if (iVar5 == 6) {
            iStack_74 = iStack_74 + 0xc;
          }
          else if (iVar5 == 7) {
            iStack_74 = iStack_74 + 6;
          }
          else if (iVar5 == 8) {
            iStack_74 = iStack_74 + 3;
          }
          else {
            iVar8 = 0xf0;
            if (8 < iVar5) {
              iVar8 = 1;
            }
            iStack_74 = iVar8 + iStack_74;
          }
          goto switchD_1400ddb85_default;
        }
      }
      iStack_74 = iVar8 + iStack_74;
      goto switchD_1400ddb85_default;
    }
  case 7:
switchD_1400ddb85_caseD_7:
    iStack_74 = iStack_7c;
    goto switchD_1400ddb85_default;
  case 2:
    if (0 < iStack_74 - local_78) {
      iStack_74 = iStack_74 - local_78;
      goto switchD_1400ddb85_default;
    }
    break;
  case 3:
    if (iStack_74 + local_78 < iStack_7c) {
      iStack_74 = local_78 + iStack_74;
      goto switchD_1400ddb85_default;
    }
    goto switchD_1400ddb85_caseD_7;
  case 4:
  case 5:
    local_res8 = 0;
    iStack_74 = local_res8;
    goto switchD_1400ddb85_default;
  case 6:
    break;
  default:
    goto switchD_1400ddb85_default;
  }
  iStack_74 = 0;
switchD_1400ddb85_default:
  *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) = (iStack_7c - local_78) - iStack_74;
  if (param_2 != 5) {
    local_38 = 0;
    local_30 = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_48 = 0;
    uStack_40 = 0;
    if (((*(longlong *)(param_1 + 0x110) != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
       (cVar3 = FUN_14001b080(param_1 + 0x108,*(longlong *)(param_1 + 0x110),&local_68,0,uVar10),
       cVar3 != '\0')) {
      iVar8 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x44);
      if (iVar8 - local_30 / 2 <= (int)local_38) {
        *(int *)(*(longlong *)(param_1 + 0xf8) + 0x44) = iVar8 + 0x5a00;
      }
    }
  }
  FUN_1400f576c(param_1);
  plVar6 = (longlong *)FUN_14010423c();
  if (plVar6 != (longlong *)0x0) {
    lVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
  }
                    /* WARNING: Could not recover jumptable at 0x0001400ddf39. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(lVar7 + 0x7d20) + 0x748))();
  return;
}


=== FUN_1400ddf60 1400ddf60

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ddf60(longlong param_1,ulonglong param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  char cVar4;
  undefined1 auStack_38 [32];
  tagPOINT local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_38;
  plVar3 = *(longlong **)(param_1 + 0xf8);
  if (param_2 == *(uint *)(param_1 + 0x3e4)) {
    if (((longlong *)*plVar3 != (longlong *)0x0) &&
       (cVar4 = (**(code **)(*(longlong *)*plVar3 + 0x18))(), cVar4 != '\0')) {
      return;
    }
    local_18.x = 0;
    local_18.y = 0;
    GetCursorPos(&local_18);
    ScreenToClient(*(HWND *)(param_1 + 0x40),&local_18);
    local_18.y = (LONG)((float)local_18.y * *(float *)(param_1 + 0x3dc));
    local_18.x = (int)((float)local_18.x * *(float *)(param_1 + 0x3d8));
    if (local_18.y < -0x96) {
      PostMessageW(*(HWND *)(param_1 + 0x40),0x115,2,0);
      return;
    }
    if (local_18.y < -0x14) {
      PostMessageW(*(HWND *)(param_1 + 0x40),0x115,0,0);
      return;
    }
    iVar2 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x24);
    if (iVar2 + 0x96 < local_18.y) {
      PostMessageW(*(HWND *)(param_1 + 0x40),0x115,3,0);
      return;
    }
    if (iVar2 + 0x14 < local_18.y) {
      PostMessageW(*(HWND *)(param_1 + 0x40),0x115,1,0);
      return;
    }
  }
  else if (param_2 == *(uint *)(plVar3 + 3)) {
    if (((longlong *)*plVar3 != (longlong *)0x0) &&
       (cVar4 = (**(code **)(*(longlong *)*plVar3 + 0x20))(), cVar4 != '\0')) {
      if (5 < *(uint *)(*(longlong *)(param_1 + 0xf8) + 0x14)) {
        local_18.x = 0;
        local_18.y = 0;
        GetCursorPos(&local_18);
        ScreenToClient(*(HWND *)(param_1 + 0x40),&local_18);
        (**(code **)(*(longlong *)**(undefined8 **)(param_1 + 0xf8) + 0x58))
                  ((longlong *)**(undefined8 **)(param_1 + 0xf8),0,local_18);
      }
      piVar1 = (int *)(*(longlong *)(param_1 + 0xf8) + 0x14);
      *piVar1 = *piVar1 + 1;
      return;
    }
  }
  else {
    FUN_1400f5620(param_1);
  }
  return;
}


