=== FUN_1400de170 1400de170

void FUN_1400de170(longlong *param_1,int param_2)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  SHORT SVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  ushort uVar8;
  ushort uVar9;
  int iVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined4 uVar13;
  undefined4 uVar14;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  int local_20;
  
  SVar4 = GetAsyncKeyState(0x10);
  uVar8 = SVar4 >> 0x1f & 4;
  SVar4 = GetAsyncKeyState(0x11);
  uVar9 = uVar8 | 8;
  if (-1 < SVar4) {
    uVar9 = uVar8;
  }
  SVar4 = GetAsyncKeyState(0x12);
  uVar8 = uVar9 | 0x20;
  if (-1 < SVar4) {
    uVar8 = uVar9;
  }
  if (param_2 == 0x26) {
    if (uVar8 == 0) {
      PostMessageW((HWND)param_1[8],0x115,0,0);
      return;
    }
    if (uVar8 != 8) {
      return;
    }
    local_28 = 0;
    lVar2 = param_1[0x22];
    uVar11 = 0;
    uVar12 = 0;
    uVar13 = 0;
    uVar14 = 0;
    local_20 = 0;
    local_28._0_4_ = 0;
    local_28._4_4_ = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_48 = 0;
    uStack_40 = 0;
    local_38 = 0;
    uStack_30 = 0;
    if (lVar2 != 0) {
      if (param_1[0x25] != 0) {
        FUN_14001b080(param_1 + 0x21,lVar2,&local_58);
      }
      if (param_1[0x25] != 0) {
        iVar10 = *(int *)(lVar2 + 0x48);
        if (iVar10 == 1) {
          iVar5 = 0xf0;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 2) {
          iVar5 = 0xa0;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 3) {
          iVar5 = 0x78;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 4) {
          iVar5 = 0x60;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 5) {
          iVar5 = 0x30;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 6) {
          iVar5 = 0x18;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 7) {
          iVar5 = 0xc;
          goto LAB_1400de2e1;
        }
        if (iVar10 == 8) {
          iVar5 = 6;
          goto LAB_1400de2e1;
        }
        iVar5 = 3;
        if (8 < iVar10) goto LAB_1400de2e1;
      }
    }
    iVar5 = 0x1e0;
LAB_1400de2e1:
    *(int *)(param_1[0x1f] + 0x28) = *(int *)(param_1[0x1f] + 0x28) + 0x1e0;
    iVar10 = *(int *)(param_1[0x1f] + 0x28);
    iVar6 = iVar10 - iVar5;
    if ((iVar6 <= (int)local_28) || (local_28._4_4_ <= iVar10 + iVar5)) {
      *(int *)(param_1[0x1f] + 0x40) = iVar6;
    }
    local_28 = 0;
    local_20 = 0;
    local_58 = 0;
    uStack_50 = 0;
    local_48 = CONCAT44(uVar12,uVar11);
    uStack_40 = CONCAT44(uVar14,uVar13);
    local_38 = 0;
    uStack_30 = 0;
    if (((param_1[0x22] != 0) && (param_1[0x25] != 0)) &&
       (cVar3 = FUN_14001b080(param_1 + 0x21,param_1[0x22],&local_58), cVar3 != '\0')) {
      iVar10 = *(int *)(param_1[0x1f] + 0x44);
      if (iVar10 - local_20 / 2 <= (int)local_28) {
        *(int *)(param_1[0x1f] + 0x44) = iVar10 + 0x5a00;
      }
    }
    (**(code **)(*param_1 + 0x330))(param_1,0,0,0);
    return;
  }
  if (param_2 != 0x28) {
    if (param_2 == 0x1b) {
      FUN_1400e63f0(param_1);
    }
    FUN_1400f5620(param_1);
    return;
  }
  if (uVar8 == 0) {
    PostMessageW((HWND)param_1[8],0x115,1,0);
    return;
  }
  if (uVar8 != 8) {
    return;
  }
  lVar2 = param_1[0x22];
  local_28 = 0;
  local_20 = 0;
  iVar10 = 0;
  iVar5 = 0;
  local_58 = 0;
  uStack_50 = 0;
  local_48 = 0;
  uStack_40 = 0;
  local_38 = 0;
  uStack_30 = 0;
  if (lVar2 != 0) {
    if (param_1[0x25] != 0) {
      FUN_14001b080(param_1 + 0x21,lVar2,&local_58);
      iVar10 = (int)local_28;
      iVar5 = local_28._4_4_;
    }
    if (param_1[0x25] != 0) {
      iVar1 = *(int *)(lVar2 + 0x48);
      if (iVar1 == 1) {
        iVar6 = 0xf0;
      }
      else if (iVar1 == 2) {
        iVar6 = 0xa0;
      }
      else if (iVar1 == 3) {
        iVar6 = 0x78;
      }
      else if (iVar1 == 4) {
        iVar6 = 0x60;
      }
      else if (iVar1 == 5) {
        iVar6 = 0x30;
      }
      else if (iVar1 == 6) {
        iVar6 = 0x18;
      }
      else if (iVar1 == 7) {
        iVar6 = 0xc;
      }
      else if (iVar1 == 8) {
        iVar6 = 6;
      }
      else {
        iVar6 = 0x1e0;
        if (8 < iVar1) {
          iVar6 = 3;
        }
      }
      goto LAB_1400de4a1;
    }
  }
  iVar6 = 0x1e0;
LAB_1400de4a1:
  *(int *)(param_1[0x1f] + 0x28) = *(int *)(param_1[0x1f] + 0x28) + -0x1e0;
  if (*(int *)(param_1[0x1f] + 0x28) < 0) {
    *(undefined4 *)(param_1[0x1f] + 0x28) = 0;
  }
  iVar1 = *(int *)(param_1[0x1f] + 0x28);
  iVar7 = iVar1 - iVar6;
  if ((iVar7 <= iVar10) || (iVar5 <= iVar1 + iVar6)) {
    *(int *)(param_1[0x1f] + 0x40) = iVar7;
  }
  (**(code **)(*param_1 + 0x330))(param_1,0,0,0);
  return;
}


