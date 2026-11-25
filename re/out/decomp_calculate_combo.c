=== FUN_1400e1880 1400e1880

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e1880(longlong param_1)

{
  char *pcVar1;
  int *piVar2;
  int iVar3;
  char *pcVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  undefined8 ****ppppuVar7;
  longlong lVar8;
  ulonglong uVar9;
  int iVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  int iVar14;
  int iVar15;
  int iVar16;
  undefined4 uVar17;
  undefined1 auStack_1b8 [32];
  int local_198;
  undefined8 ****local_190;
  undefined8 uStack_188;
  undefined8 local_180;
  ulonglong local_178;
  longlong local_170 [4];
  char *local_150;
  char *pcStack_148;
  longlong local_140;
  undefined1 local_138 [16];
  undefined1 local_128 [32];
  longlong *local_108;
  longlong *local_100;
  longlong *local_e8;
  longlong *local_e0;
  ulonglong local_b0;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1b8;
  iVar14 = 0;
  local_198 = 0;
  local_150 = (char *)0x0;
  pcStack_148 = (char *)0x0;
  local_140 = 0;
  lVar8 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
  if ((*(int *)(lVar8 + 4) < 1) && (DAT_140406703 == '\0')) {
    FUN_14004b1e0(lVar8,lVar8 + 0x328,&local_150);
  }
  else {
    FUN_14004beb0(lVar8,lVar8 + 0x328,&local_150);
  }
  FUN_14004dcc0(local_150,pcStack_148,(longlong)pcStack_148 - (longlong)local_150 >> 4);
  iVar10 = 0;
  iVar12 = 0;
  iVar11 = 0;
  iVar15 = 0;
  iVar13 = 0;
  iVar16 = 0;
  local_198 = 0;
  if (local_150 != pcStack_148) {
    pcVar4 = local_150 + 0xc;
    local_198 = 0;
    do {
      switch(*(undefined4 *)(pcVar4 + -8)) {
      case 1:
      case 2:
      case 4:
        iVar10 = iVar10 + 1;
        break;
      case 3:
        iVar13 = iVar13 + 1;
        break;
      case 5:
        iVar3 = iVar10 + 1;
        if (*(int *)(pcVar4 + -4) != 1) {
          iVar12 = iVar12 + 1;
          iVar3 = iVar10;
        }
        iVar10 = iVar3;
        iVar3 = iVar14 + 1;
        if (*pcVar4 == '\0') {
          iVar3 = iVar14;
        }
        iVar14 = iVar3;
        break;
      case 6:
        iVar3 = iVar10 + 1;
        if (*(int *)(pcVar4 + -4) != 1) {
          iVar11 = iVar11 + 1;
          iVar3 = iVar10;
        }
        iVar10 = iVar3;
        iVar3 = iVar16 + 1;
        if (*pcVar4 == '\0') {
          iVar3 = iVar16;
        }
        iVar16 = iVar3;
        break;
      case 7:
        iVar15 = iVar15 + 1;
        break;
      case 8:
      case 9:
      case 10:
        iVar15 = iVar15 + 1;
        if (*pcVar4 != '\0') {
          local_198 = local_198 + 1;
        }
      }
      pcVar1 = pcVar4 + 4;
      pcVar4 = pcVar4 + 0x10;
    } while (pcVar1 != pcStack_148);
  }
  FUN_1402d2e00(local_138,0,0xf8);
  uVar17 = FUN_140046310(local_138);
  puVar5 = (undefined8 *)FUN_1400c0ae0(uVar17,local_170,0x183);
  uVar6 = FUN_140058700(local_128,*puVar5);
  FUN_140058700(uVar6,&DAT_1403484c8);
  LOCK();
  piVar2 = (int *)(local_170[0] + -8);
  iVar3 = *piVar2;
  *piVar2 = *piVar2 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (**(code **)(**(longlong **)(local_170[0] + -0x18) + 8))();
  }
  uVar6 = FUN_140058700(local_128,L"TOTAL: ");
  uVar6 = FUN_1400e6570(uVar6,(longlong)pcStack_148 - (longlong)local_150 >> 4);
  FUN_140058700(uVar6,&DAT_1403484c8);
  FUN_140058700(local_128,L"------\r\n");
  uVar6 = FUN_140058700(local_128,L"TAP: ");
  uVar6 = FUN_140056f10(uVar6,iVar10);
  FUN_140058700(uVar6,&DAT_1403484c8);
  uVar6 = FUN_140058700(local_128,L"HOLD: ");
  uVar6 = FUN_140056f10(uVar6,iVar12);
  uVar6 = FUN_140058700(uVar6,L" (inj: ");
  uVar6 = FUN_140056f10(uVar6,iVar14);
  FUN_140058700(uVar6,&DAT_140393d68);
  uVar6 = FUN_140058700(local_128,L"SLIDE: ");
  uVar6 = FUN_140056f10(uVar6,iVar11);
  uVar6 = FUN_140058700(uVar6,L" (inj: ");
  uVar6 = FUN_140056f10(uVar6,iVar16);
  FUN_140058700(uVar6,&DAT_140393d68);
  uVar6 = FUN_140058700(local_128,L"AIR: ");
  uVar6 = FUN_140056f10(uVar6,iVar15);
  uVar6 = FUN_140058700(uVar6,L" (inj: ");
  uVar6 = FUN_140056f10(uVar6,local_198);
  FUN_140058700(uVar6,&DAT_140393d68);
  uVar6 = FUN_140058700(local_128,L"FLICK: ");
  uVar6 = FUN_140056f10(uVar6,iVar13);
  FUN_140058700(uVar6,&DAT_1403484c8);
  uStack_188 = 0;
  local_180 = 0;
  local_178 = 7;
  local_190 = (undefined8 ****)0x0;
  local_198 = 2;
  local_170[1] = 0;
  local_170[2] = 0;
  if ((((byte)local_b0 & 0x22) == 2) || (*local_e0 == 0)) {
    if (((local_b0 & 4) == 0) && (*local_e8 != 0)) {
      lVar8 = *local_108;
    }
    else {
      lVar8 = 0;
    }
  }
  else {
    lVar8 = *local_100;
  }
  if (lVar8 != 0) {
    FUN_14000cf80(&local_190);
  }
  ppppuVar7 = &local_190;
  if (7 < local_178) {
    ppppuVar7 = local_190;
  }
  FUN_140100198(ppppuVar7,0x80000040,0);
  FUN_140002a40(&local_190);
  FUN_140043bf0(local_138);
  if (local_150 != (char *)0x0) {
    uVar9 = local_140 - (longlong)local_150 & 0xfffffffffffffff0;
    if (0xfff < uVar9) {
      if ((char *)0x1f < local_150 + (-8 - *(longlong *)(local_150 + -8))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_150 + -8),uVar9 + 0x27);
      }
    }
    FUN_140004c40();
  }
  return;
}


