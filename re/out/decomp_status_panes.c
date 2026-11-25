=== BPM %.2f @ FUN_1400dd6b0 1400dd6b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400dd6b0(longlong param_1,longlong *param_2)

{
  int iVar1;
  wchar_t *pwVar2;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  int local_40;
  undefined1 local_38 [32];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0') {
    (*(code *)((undefined8 *)*param_2)[3])(param_2,&DAT_14034796c);
    return;
  }
  (**(code **)*param_2)(param_2,1);
  iVar1 = (int)param_2[1];
  if (iVar1 == 0x81) {
    pwVar2 = L"BPM %.2f";
    local_48 = DAT_140406800;
  }
  else {
    if (iVar1 == 0x14a) {
      local_40 = DAT_1404067f8 + 1;
      local_48 = CONCAT44(local_48._4_4_,DAT_1404067f4 + 1);
      FUN_1400e7c10(local_38,0x10,0xffffffffffffffff,L"%d : %d");
      goto LAB_1400dd78e;
    }
    if (iVar1 != 0x155) goto LAB_1400dd78e;
    pwVar2 = L"COMBO %d";
    local_48 = CONCAT44(local_48._4_4_,DAT_140406818);
  }
  FUN_1400e7c10(local_38,0x10,0xffffffffffffffff,pwVar2);
LAB_1400dd78e:
  (**(code **)(*param_2 + 0x18))(param_2,local_38);
  return;
}


=== BPM %.2f @ FUN_1400dce10 1400dce10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400dce10(longlong *param_1,undefined4 param_2)

{
  int iVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined8 uVar4;
  longlong lVar5;
  uint uVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  int iVar10;
  undefined4 uVar11;
  undefined1 auStack_98 [32];
  undefined8 local_78;
  int local_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  undefined4 local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  switch(param_2) {
  case 1:
    FUN_1400e63f0(param_1);
    *(undefined1 *)(param_1[0x1f] + 0x30) = 1;
    break;
  case 2:
    *(undefined1 *)(param_1[0x1f] + 0x30) = 0;
    break;
  case 3:
    lVar5 = param_1[0x1f];
    if (*(char *)(lVar5 + 0x30) != '\0') {
      local_38._0_4_ = 0;
      lVar2 = param_1[0x22];
      local_38 = 0;
      local_30 = 0;
      local_38._4_4_ = 0;
      local_68 = 0;
      uStack_60 = 0;
      local_58 = 0;
      uStack_50 = 0;
      local_48 = 0;
      uStack_40 = 0;
      iVar10 = local_38._4_4_;
      iVar9 = (int)local_38;
      if (lVar2 == 0) {
LAB_1400dcf69:
        uVar6 = 0x1e0;
      }
      else {
        if (param_1[0x25] != 0) {
          FUN_14001b080(param_1 + 0x21,lVar2,&local_68);
        }
        iVar10 = local_38._4_4_;
        iVar9 = (int)local_38;
        if (param_1[0x25] == 0) goto LAB_1400dcf69;
        iVar7 = *(int *)(lVar2 + 0x48);
        if (iVar7 == 1) {
          uVar6 = 0xf0;
        }
        else if (iVar7 == 2) {
          uVar6 = 0xa0;
        }
        else if (iVar7 == 3) {
          uVar6 = 0x78;
        }
        else if (iVar7 == 4) {
          uVar6 = 0x60;
        }
        else if (iVar7 == 5) {
          uVar6 = 0x30;
        }
        else if (iVar7 == 6) {
          uVar6 = 0x18;
        }
        else if (iVar7 == 7) {
          uVar6 = 0xc;
        }
        else if (iVar7 == 8) {
          uVar6 = 6;
        }
        else {
          uVar6 = 0x1e0;
          if (8 < iVar7) {
            uVar6 = 3;
          }
        }
      }
      *(undefined4 *)(lVar5 + 0x2c) = DAT_1404067f0;
      lVar5 = param_1[0x1f];
      iVar7 = *(int *)(lVar5 + 0x2c);
      if (DAT_1404066dc == '\0') {
        if (((int)(iVar7 - uVar6) <= iVar9) || (iVar10 <= (int)(iVar7 + uVar6))) {
          *(uint *)(lVar5 + 0x40) = iVar7 - uVar6;
        }
      }
      else {
        *(uint *)(lVar5 + 0x40) = iVar7 - (uVar6 >> 1);
      }
      (**(code **)(*param_1 + 0x330))(param_1,0,0,0);
    }
    break;
  case 4:
    break;
  case 5:
    plVar3 = (longlong *)FUN_14010423c();
    if (plVar3 == (longlong *)0x0) {
      lVar5 = 0;
    }
    else {
      lVar5 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    }
    plVar3 = (longlong *)(lVar5 + 0x67f0);
    if (plVar3 != (longlong *)0x0) {
      local_78 = CONCAT44(local_78._4_4_,DAT_140406818);
      FUN_1400e7c10(&local_68,0x10,0xffffffffffffffff,L"COMBO %d");
      (**(code **)(*plVar3 + 0x640))(plVar3,0x155,&local_68,1);
      local_78 = DAT_140406800;
      FUN_1400e7c10(&local_68,0x10,0xffffffffffffffff,L"BPM %.2f");
      (**(code **)(*plVar3 + 0x640))(plVar3,0x81,&local_68,1);
      local_70 = DAT_1404067f8 + 1;
      local_78 = CONCAT44(local_78._4_4_,DAT_1404067f4 + 1);
      FUN_1400e7c10(&local_68,0x10,0xffffffffffffffff,L"%d : %d");
      (**(code **)(*plVar3 + 0x640))(plVar3,0x14a,&local_68,1);
    }
    break;
  case 6:
    lVar5 = param_1[0x22];
    local_38 = 0;
    local_30 = 0;
    local_38._0_4_ = 0;
    local_38._4_4_ = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_48 = 0;
    uStack_40 = 0;
    iVar10 = (int)local_38;
    iVar9 = local_38._4_4_;
    if (lVar5 == 0) {
LAB_1400dd0bc:
      iVar7 = 0x1e0;
    }
    else {
      if (param_1[0x25] != 0) {
        FUN_14001b080(param_1 + 0x21,lVar5,&local_68);
      }
      iVar10 = (int)local_38;
      iVar9 = local_38._4_4_;
      if (param_1[0x25] == 0) goto LAB_1400dd0bc;
      iVar1 = *(int *)(lVar5 + 0x48);
      if (iVar1 == 1) {
        iVar7 = 0xf0;
      }
      else if (iVar1 == 2) {
        iVar7 = 0xa0;
      }
      else if (iVar1 == 3) {
        iVar7 = 0x78;
      }
      else if (iVar1 == 4) {
        iVar7 = 0x60;
      }
      else if (iVar1 == 5) {
        iVar7 = 0x30;
      }
      else if (iVar1 == 6) {
        iVar7 = 0x18;
      }
      else if (iVar1 == 7) {
        iVar7 = 0xc;
      }
      else if (iVar1 == 8) {
        iVar7 = 6;
      }
      else {
        iVar7 = 0x1e0;
        if (8 < iVar1) {
          iVar7 = 3;
        }
      }
    }
    iVar1 = *(int *)(param_1[0x1f] + 0x28);
    iVar8 = iVar1 - iVar7;
    if ((iVar8 <= iVar10) || (iVar9 <= iVar1 + iVar7)) {
      *(int *)(param_1[0x1f] + 0x40) = iVar8;
    }
    goto LAB_1400dd20b;
  case 7:
    lVar5 = param_1[0x22];
    local_38 = 0;
    local_30 = 0;
    iVar9 = 0;
    local_38._4_4_ = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_48 = 0;
    uStack_40 = 0;
    iVar10 = local_38._4_4_;
    if (lVar5 == 0) {
LAB_1400dd1b9:
      iVar7 = 0x1e0;
    }
    else {
      iVar9 = 0;
      if (param_1[0x25] != 0) {
        FUN_14001b080(param_1 + 0x21,lVar5,&local_68);
        iVar9 = (int)local_38;
      }
      iVar10 = local_38._4_4_;
      if (param_1[0x25] == 0) goto LAB_1400dd1b9;
      iVar1 = *(int *)(lVar5 + 0x48);
      if (iVar1 == 1) {
        iVar7 = 0xf0;
      }
      else if (iVar1 == 2) {
        iVar7 = 0xa0;
      }
      else if (iVar1 == 3) {
        iVar7 = 0x78;
      }
      else if (iVar1 == 4) {
        iVar7 = 0x60;
      }
      else if (iVar1 == 5) {
        iVar7 = 0x30;
      }
      else if (iVar1 == 6) {
        iVar7 = 0x18;
      }
      else if (iVar1 == 7) {
        iVar7 = 0xc;
      }
      else if (iVar1 == 8) {
        iVar7 = 6;
      }
      else {
        iVar7 = 0x1e0;
        if (8 < iVar1) {
          iVar7 = 3;
        }
      }
    }
    iVar1 = *(int *)(param_1[0x1f] + 0x28);
    iVar8 = iVar1 - iVar7;
    if ((iVar8 <= iVar9) || (iVar10 <= iVar1 + iVar7)) {
      *(int *)(param_1[0x1f] + 0x40) = iVar8;
    }
    plVar3 = (longlong *)FUN_14010423c();
    if (plVar3 == (longlong *)0x0) {
      uVar4 = 0;
    }
    else {
      uVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    }
    uVar4 = FUN_1400e9a50(uVar4);
    FUN_140044430(uVar4);
LAB_1400dd20b:
    uVar4 = 0;
    plVar3 = (longlong *)FUN_14010423c();
    if (plVar3 != (longlong *)0x0) {
      uVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    }
    uVar4 = FUN_1400e9a50(uVar4);
    uVar11 = FUN_140048b30(*(undefined8 *)(param_1[0x1d] + 0x180),
                           *(undefined4 *)(param_1[0x1f] + 0x28));
    FUN_140044120(uVar4,uVar11);
    (**(code **)(*param_1 + 0x330))(param_1,0,0,0);
    break;
  default:
    goto switchD_1400dce58_default;
  }
switchD_1400dce58_default:
  return;
}


