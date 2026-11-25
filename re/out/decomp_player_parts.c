=== 14000b6a0 <no function>
=== FUN_14000a5a0 14000a5a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14000a5a0(longlong param_1)

{
  int iVar1;
  undefined4 uVar2;
  undefined8 uVar3;
  undefined8 *puVar4;
  undefined8 ***pppuVar5;
  undefined8 ***pppuVar6;
  undefined8 ***pppuVar7;
  longlong lVar8;
  ulonglong uVar9;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  undefined8 ***local_108;
  longlong local_100;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 local_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b8 [32];
  undefined1 local_98 [32];
  undefined8 ***local_78;
  undefined8 uStack_70;
  longlong local_68;
  ulonglong local_60;
  undefined8 ***local_58;
  undefined8 uStack_50;
  longlong local_48;
  ulonglong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  if (*(int *)(param_1 + 8) != 0) {
    BASS_ChannelStop();
  }
  uStack_70 = 0;
  local_68 = 0;
  local_60 = 7;
  local_78 = (undefined8 ***)0x0;
  local_58 = (undefined8 ***)0x0;
  uStack_50 = 0;
  local_48 = 0;
  local_40 = 0;
  lVar8 = -1;
  do {
    lVar8 = lVar8 + 1;
  } while (*(short *)(*(longlong *)(*(longlong *)(param_1 + 0x78) + 0x48) + lVar8 * 2) != 0);
  FUN_140003b50(&local_58);
  if ((local_48 != 0) &&
     (lVar8 = *(longlong *)(*(longlong *)(param_1 + 0x78) + 0x180),
     *(longlong *)(lVar8 + 0x130) != 0)) {
    puVar4 = (undefined8 *)(lVar8 + 0x120);
    if (7 < *(ulonglong *)(lVar8 + 0x138)) {
      puVar4 = (undefined8 *)*puVar4;
    }
    local_d8 = 0;
    uStack_d0 = 0;
    local_c8 = 0;
    local_c0 = 0;
    FUN_140003b50(&local_d8,puVar4,*(undefined8 *)(lVar8 + 0x130));
    pppuVar5 = &local_58;
    if (7 < local_40) {
      pppuVar5 = local_58;
    }
    local_f8 = 0;
    uStack_f0 = 0;
    local_e8 = 0;
    local_e0 = 0;
    FUN_140003b50(&local_f8,pppuVar5,local_48);
    uVar3 = FUN_14000c860(&local_f8,local_98);
    uVar3 = FUN_14000ce10(local_b8,uVar3,&local_d8);
    FUN_140003010(&local_78,uVar3);
    FUN_140002a40(local_b8);
    FUN_140002a40(local_98);
    FUN_140002a40(&local_f8);
    FUN_140002a40(&local_d8);
  }
  uVar9 = local_60;
  lVar8 = local_68;
  pppuVar5 = local_78;
  local_108 = &local_78;
  if (7 < local_60) {
    local_108 = local_78;
  }
  local_100 = local_68;
  pppuVar7 = (undefined8 ***)(param_1 + 0x80);
  iVar1 = FUN_14000c660(pppuVar7,&local_108);
  if (iVar1 != 0) {
    if (*(int *)(param_1 + 8) != 0) {
      BASS_StreamFree();
      pppuVar5 = local_78;
      lVar8 = local_68;
      uVar9 = local_60;
    }
    *(undefined4 *)(param_1 + 8) = 0;
  }
  if ((undefined8 ****)pppuVar7 != &local_78) {
    pppuVar6 = &local_78;
    if (7 < uVar9) {
      pppuVar6 = pppuVar5;
    }
    FUN_14000cf80(pppuVar7,pppuVar6,lVar8);
    pppuVar5 = local_78;
    lVar8 = local_68;
    uVar9 = local_60;
  }
  if ((*(int *)(param_1 + 8) == 0) && (lVar8 != 0)) {
    pppuVar7 = &local_78;
    if (7 < uVar9) {
      pppuVar7 = pppuVar5;
    }
    local_118 = 0x80020000;
    uVar2 = BASS_StreamCreateFile(0,pppuVar7,0,0);
    *(undefined4 *)(param_1 + 8) = uVar2;
    BASS_ChannelSetAttribute(uVar2,2,(float)DAT_1404066f4 / DAT_14039876c);
    BASS_ChannelGetAttribute(*(undefined4 *)(param_1 + 8),1,param_1 + 0xc);
  }
  FUN_14000b6b0(param_1,4);
  FUN_140002a40(&local_58);
  FUN_140002a40(&local_78);
  return;
}


=== FUN_14000b020 14000b020

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14000b020(longlong param_1,undefined8 *param_2,int param_3)

{
  uint uVar1;
  longlong *plVar2;
  longlong lVar3;
  undefined8 *puVar4;
  int iVar5;
  longlong *plVar6;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  undefined8 local_58;
  undefined1 uStack_50;
  undefined7 uStack_4f;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  plVar2 = (longlong *)param_2[1];
  for (plVar6 = (longlong *)*param_2; plVar6 != plVar2; plVar6 = plVar6 + 2) {
    lVar3 = *plVar6;
    if (((*(longlong *)(lVar3 + 0x60) - *(longlong *)(lVar3 + 0x58) & 0xfffffffffffffff0U) != 0) ||
       (param_3 <= *(int *)(lVar3 + 0x4c))) {
      uVar1 = *(uint *)(lVar3 + 0x24);
      if (uVar1 == 10) {
        if (*(int *)(lVar3 + 0x44) == 0x7fffffff) {
          if (param_3 <= *(int *)(lVar3 + 0x4c)) {
            uStack_50 = 0;
            local_68 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180));
            puVar4 = *(undefined8 **)(param_1 + 0x68);
            uStack_60 = 0;
            if (puVar4 == *(undefined8 **)(param_1 + 0x70)) {
              FUN_14000bd60(param_1 + 0x60,puVar4,&local_68);
            }
            else {
              *puVar4 = local_68;
              *(undefined4 *)(puVar4 + 1) = 0;
              *(undefined4 *)((longlong)puVar4 + 0xc) = uStack_5c;
              puVar4[2] = local_58;
              puVar4[3] = CONCAT71(uStack_4f,uStack_50);
              *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
            }
          }
        }
        else if ((*(int *)(lVar3 + 0x44) != 0) &&
                (iVar5 = *(int *)(lVar3 + 0x4c),
                iVar5 <= *(int *)(*(longlong *)(*(longlong *)(lVar3 + 0x60) + -0x10) + 0x4c))) {
          do {
            if (param_3 <= iVar5) {
              uStack_50 = 0;
              local_68 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180),iVar5)
              ;
              puVar4 = *(undefined8 **)(param_1 + 0x68);
              uStack_60 = 0;
              if (puVar4 == *(undefined8 **)(param_1 + 0x70)) {
                FUN_14000bd60(param_1 + 0x60,puVar4,&local_68);
              }
              else {
                *puVar4 = local_68;
                *(undefined4 *)(puVar4 + 1) = 0;
                *(undefined4 *)((longlong)puVar4 + 0xc) = uStack_5c;
                puVar4[2] = local_58;
                puVar4[3] = CONCAT71(uStack_4f,uStack_50);
                *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
              }
            }
            iVar5 = iVar5 + *(int *)(*plVar6 + 0x44);
          } while (iVar5 <= *(int *)(*(longlong *)(*(longlong *)(*plVar6 + 0x60) + -0x10) + 0x4c));
        }
      }
      else if ((((0xc < uVar1) || ((0x1360U >> (uVar1 & 0x1f) & 1) == 0)) ||
               ((*(int *)(lVar3 + 0x28) - 3U & 0xfffffffc) != 0)) || (*(int *)(lVar3 + 0x28) == 5))
      {
        if (param_3 <= *(int *)(lVar3 + 0x4c)) {
          uStack_50 = 0;
          local_68 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180));
          puVar4 = *(undefined8 **)(param_1 + 0x68);
          uStack_60 = 0;
          if (puVar4 == *(undefined8 **)(param_1 + 0x70)) {
            FUN_14000bd60(param_1 + 0x60,puVar4,&local_68);
          }
          else {
            *puVar4 = local_68;
            *(undefined4 *)(puVar4 + 1) = 0;
            *(undefined4 *)((longlong)puVar4 + 0xc) = uStack_5c;
            puVar4[2] = local_58;
            puVar4[3] = CONCAT71(uStack_4f,uStack_50);
            *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
          }
        }
        FUN_14000b020(param_1,*plVar6 + 0x58,param_3);
      }
    }
  }
  return;
}


=== FUN_14004b1e0 14004b1e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14004b1e0(longlong param_1,longlong *param_2,longlong param_3)

{
  longlong *plVar1;
  longlong *plVar2;
  undefined4 uVar3;
  int iVar4;
  undefined8 *puVar5;
  longlong lVar6;
  bool bVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  double dVar12;
  double dVar13;
  int *piVar14;
  longlong lVar15;
  longlong *plVar16;
  longlong *plVar17;
  longlong lVar18;
  int *piVar19;
  int iVar20;
  longlong *plVar21;
  uint uVar22;
  ulonglong uVar23;
  longlong lVar24;
  uint uVar25;
  longlong *plVar26;
  double dVar27;
  undefined1 auStack_168 [32];
  longlong local_148;
  int local_140 [2];
  longlong *local_138;
  int local_130 [2];
  longlong *local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *local_110;
  longlong *local_108;
  undefined8 local_100;
  int iStack_f8;
  uint uStack_f4;
  int *local_f0;
  int *piStack_e8;
  int *local_e0;
  longlong local_d8;
  longlong *plStack_d0;
  longlong local_c8;
  int *piStack_c0;
  int *local_b8;
  ulonglong local_b0;
  
  dVar13 = DAT_140398738;
  dVar12 = DAT_140398720;
  dVar11 = DAT_140398710;
  dVar10 = DAT_140398708;
  dVar9 = DAT_1403986f8;
  dVar8 = DAT_140398678;
  local_b0 = DAT_1403f19c0 ^ (ulonglong)auStack_168;
  local_c8 = 0;
  piStack_c0 = (int *)0x0;
  local_b8 = (int *)0x0;
  local_138 = (longlong *)*param_2;
  local_110 = (longlong *)param_2[1];
  local_148 = param_1;
  local_108 = param_2;
  if (local_138 == local_110) {
LAB_14004bdeb:
    if (local_c8 != 0) {
      uVar23 = (longlong)local_b8 - local_c8 & 0xfffffffffffffffc;
      lVar18 = local_c8;
      if (0xfff < uVar23) {
        uVar23 = uVar23 + 0x27;
        lVar18 = *(longlong *)(local_c8 + -8);
        if (0x1f < (local_c8 - lVar18) - 8U) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34();
        }
      }
      FUN_140004c40(lVar18,uVar23);
    }
    return;
  }
LAB_14004b2a9:
  uVar22 = uStack_f4;
  plVar16 = local_138;
  local_100 = 0;
  iStack_f8 = 0;
  uStack_f4 = uStack_f4 & 0xffffff00;
  lVar18 = *local_138;
  uVar3 = *(undefined4 *)(lVar18 + 0x24);
  switch(uVar3) {
  case 1:
  case 3:
  case 4:
  case 7:
    local_100 = CONCAT44(uVar3,*(undefined4 *)(lVar18 + 0x4c));
    goto LAB_14004b2f1;
  case 2:
    bVar7 = false;
    if ((*(char *)(local_148 + 0x23b) != '\0') || (0 < *(int *)(local_148 + 4))) {
      plVar26 = (longlong *)local_108[1];
      plVar21 = (longlong *)*local_108;
      if (plVar21 != plVar26) {
        piVar19 = piStack_c0;
        do {
          lVar18 = *plVar21;
          if ((*(int *)(lVar18 + 0x24) - 5U < 2) && (*(int *)(lVar18 + 0x28) == 1)) {
            lVar24 = *plVar16;
            if ((*(int *)(lVar24 + 0x4c) == *(int *)(lVar18 + 0x4c)) &&
               ((*(int *)(lVar24 + 0x38) == *(int *)(lVar18 + 0x38) &&
                (*(int *)(lVar24 + 0x3c) == *(int *)(lVar18 + 0x3c))))) {
              piVar14 = (int *)thunk_FUN_1400f0ec0(local_c8,piVar19,*(undefined4 *)(lVar18 + 0x20));
              piVar19 = piStack_c0;
              if (piVar14 == piStack_c0) {
                bVar7 = true;
                local_140[0] = *(int *)(*plVar21 + 0x20);
                if (piStack_c0 == local_b8) {
                  FUN_140009c70(&local_c8,piStack_c0,local_140);
                  piVar19 = piStack_c0;
                }
                else {
                  *piStack_c0 = local_140[0];
                  piStack_c0 = piStack_c0 + 1;
                  piVar19 = piStack_c0;
                }
              }
            }
          }
          plVar21 = plVar21 + 2;
        } while (plVar21 != plVar26);
        lVar18 = *plVar16;
        if (bVar7) break;
      }
    }
    local_100 = CONCAT44(*(undefined4 *)(lVar18 + 0x24),*(undefined4 *)(lVar18 + 0x4c));
LAB_14004b2f1:
    iStack_f8 = *(int *)(lVar18 + 0x28);
LAB_14004b2f8:
    puVar5 = *(undefined8 **)(param_3 + 8);
    if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
      FUN_14003cb70(param_3,puVar5,&local_100);
    }
    else {
      *puVar5 = local_100;
      puVar5[1] = CONCAT44(uStack_f4,iStack_f8);
      *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
    }
    break;
  case 5:
  case 6:
    iVar20 = *(int *)(lVar18 + 0x28);
    if ((iVar20 != 1) ||
       ((*(longlong *)(lVar18 + 0x60) - *(longlong *)(lVar18 + 0x58) & 0xfffffffffffffff0U) == 0))
    break;
    local_100 = CONCAT44(uVar3,*(undefined4 *)(lVar18 + 0x4c));
    puVar5 = *(undefined8 **)(param_3 + 8);
    iStack_f8 = iVar20;
    if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
      FUN_14003cb70(param_3,puVar5,&local_100);
    }
    else {
      *puVar5 = local_100;
      puVar5[1] = CONCAT44(uVar22,1) & 0xffffff00ffffffff;
      *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
    }
    lVar18 = *(longlong *)(*plVar16 + 0x60);
    lVar24 = *(longlong *)(lVar18 + -0x10);
    local_140[0] = *(int *)(lVar24 + 0x4c);
    plVar26 = *(longlong **)(lVar24 + 0x60);
    plVar21 = *(longlong **)(lVar24 + 0x58);
    while( true ) {
      local_128 = plVar21;
      if (plVar21 == plVar26) break;
      if (*(int *)(*plVar21 + 0x24) == 7) {
        if (plVar16[1] != 0) {
          LOCK();
          piVar19 = (int *)(plVar16[1] + 8);
          *piVar19 = *piVar19 + 1;
          UNLOCK();
        }
        lVar24 = *plVar16;
        plVar16 = (longlong *)local_138[1];
        lVar6 = *(longlong *)(lVar24 + 0x58);
        iVar20 = (int)(*(longlong *)(lVar24 + 0x60) - lVar6 >> 4);
        plVar17 = plVar16;
        if (-1 < iVar20 + -2) {
          lVar15 = (longlong)iVar20 + -2;
          lVar24 = *(longlong *)(lVar6 + 8 + lVar15 * 0x10);
          if (lVar24 != 0) {
            LOCK();
            piVar19 = (int *)(lVar24 + 8);
            *piVar19 = *piVar19 + 1;
            UNLOCK();
          }
          lVar24 = *(longlong *)(lVar6 + lVar15 * 0x10);
          plVar17 = *(longlong **)(lVar6 + 8 + lVar15 * 0x10);
          if (plVar16 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar16 + 1;
            lVar6 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar16)(plVar16);
              LOCK();
              piVar19 = (int *)((longlong)plVar16 + 0xc);
              iVar20 = *piVar19;
              *piVar19 = *piVar19 + -1;
              UNLOCK();
              if (iVar20 == 1) {
                (**(code **)(*plVar16 + 8))(plVar16);
              }
            }
          }
        }
        plVar16 = *(longlong **)(local_148 + 0x358);
        dVar27 = dVar10;
        if (plVar16 == *(longlong **)(local_148 + 0x360)) goto LAB_14004b569;
        goto LAB_14004b552;
      }
      plVar21 = plVar21 + 2;
    }
    goto LAB_14004b607;
  case 8:
  case 9:
    if ((*(int *)(lVar18 + 0x28) == 1) &&
       ((*(longlong *)(lVar18 + 0x60) - *(longlong *)(lVar18 + 0x58) & 0xfffffffffffffff0U) != 0)) {
      local_f0 = (int *)0x0;
      piStack_e8 = (int *)0x0;
      local_e0 = (int *)0x0;
      if (local_138[1] != 0) {
        LOCK();
        piVar19 = (int *)(local_138[1] + 8);
        *piVar19 = *piVar19 + 1;
        UNLOCK();
      }
      lVar18 = *local_138;
      plVar21 = (longlong *)local_138[1];
      plVar16 = *(longlong **)(lVar18 + 0x60);
      plVar26 = *(longlong **)(lVar18 + 0x58);
      local_d8 = lVar18;
      local_120 = plVar21;
      plStack_d0 = plVar21;
      piVar19 = piStack_e8;
      lVar24 = local_148;
      plVar17 = local_138;
      while( true ) {
        local_138 = plVar17;
        piStack_e8 = piVar19;
        if (plVar26 == plVar16) break;
        if (1 < *(int *)(*plVar26 + 0x28) - 3U) {
          plVar17 = *(longlong **)(lVar24 + 0x358);
          dVar27 = dVar10;
          if (plVar17 != *(longlong **)(lVar24 + 0x360)) {
            do {
              if (*(int *)(lVar18 + 0x4c) < *(int *)(*plVar17 + 0x20)) break;
              dVar27 = *(double *)(*plVar17 + 0x28);
              plVar17 = plVar17 + 2;
            } while (plVar17 != *(longlong **)(lVar24 + 0x360));
          }
          if (dVar9 <= dVar27) {
            if (dVar10 <= dVar27) {
              if (dVar11 <= dVar27) {
                if (dVar12 <= dVar27) {
                  uVar22 = (dVar27 < dVar13) + 1;
                }
                else {
                  uVar22 = 4;
                }
              }
              else {
                uVar22 = 8;
              }
            }
            else {
              uVar22 = 0x10;
            }
          }
          else {
            uVar22 = 0x20;
          }
          dVar27 = ceil((double)(*(int *)(*plVar26 + 0x4c) - *(int *)(lVar18 + 0x4c)) /
                        (double)(int)(0x780 / (ulonglong)uVar22));
          dVar27 = dVar27 - dVar8;
          if (dVar27 <= 0.0) {
            dVar27 = 0.0;
          }
          plVar17 = plVar21;
          if (1 < (int)dVar27) {
            iVar20 = 0xf00;
            uVar23 = (ulonglong)((int)dVar27 - 1);
            do {
              local_130[0] = iVar20 / (int)uVar22 + *(int *)(lVar18 + 0x4c);
              if (piStack_e8 == local_e0) {
                FUN_140009c70(&local_f0,piStack_e8,local_130);
              }
              else {
                *piStack_e8 = local_130[0];
                piStack_e8 = piStack_e8 + 1;
              }
              iVar20 = iVar20 + 0x780;
              uVar23 = uVar23 - 1;
            } while (uVar23 != 0);
            plVar17 = local_120;
          }
          uVar22 = uStack_f4;
          lVar18 = *plVar26;
          iVar20 = *(int *)(lVar18 + 0x28);
          if ((iVar20 == 2) || (iVar20 == 5)) {
            local_100 = CONCAT44(*(undefined4 *)(lVar18 + 0x24),*(undefined4 *)(lVar18 + 0x4c));
            uStack_f4 = uStack_f4 & 0xffffff00;
            puVar5 = *(undefined8 **)(param_3 + 8);
            iStack_f8 = iVar20;
            if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
              FUN_14003cb70(param_3,puVar5,&local_100);
            }
            else {
              *puVar5 = local_100;
              puVar5[1] = CONCAT44(uVar22,iVar20) & 0xffffff00ffffffff;
              *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
            }
          }
          if (plVar26[1] != 0) {
            LOCK();
            piVar19 = (int *)(plVar26[1] + 8);
            *piVar19 = *piVar19 + 1;
            UNLOCK();
          }
          lVar18 = *plVar26;
          plVar21 = (longlong *)plVar26[1];
          local_120 = plVar21;
          local_d8 = lVar18;
          plStack_d0 = plVar21;
          if (plVar17 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar17 + 1;
            lVar24 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar24 == 1) {
              (**(code **)*plVar17)(plVar17);
              LOCK();
              piVar19 = (int *)((longlong)plVar17 + 0xc);
              iVar20 = *piVar19;
              *piVar19 = *piVar19 + -1;
              UNLOCK();
              if (iVar20 == 1) {
                (**(code **)(*plVar17 + 8))(plVar17);
              }
            }
          }
          lVar24 = local_148;
        }
        plVar26 = plVar26 + 2;
        piVar19 = piStack_e8;
        plVar17 = local_138;
      }
      for (piVar14 = local_f0; piVar14 != piVar19; piVar14 = piVar14 + 1) {
        if (*(char *)(lVar24 + 0x238) == '\0') {
LAB_14004bc16:
          local_100 = CONCAT44(*(undefined4 *)(*plVar17 + 0x24),*piVar14);
          iStack_f8 = 0;
          uStack_f4._1_3_ = (undefined3)(uStack_f4 >> 8);
          uStack_f4 = CONCAT31(uStack_f4._1_3_,1);
          puVar5 = *(undefined8 **)(param_3 + 8);
          if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
            FUN_14003cb70(param_3,puVar5,&local_100);
            lVar24 = local_148;
          }
          else {
            *puVar5 = local_100;
            puVar5[1] = (ulonglong)uStack_f4 << 0x20;
            *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
          }
        }
        else {
          dVar27 = dVar8;
          for (plVar16 = *(longlong **)(lVar24 + 0x340); plVar16 != *(longlong **)(lVar24 + 0x348);
              plVar16 = plVar16 + 2) {
            lVar18 = *plVar16;
            if (*(int *)(lVar18 + 0x24) == *(int *)(*plVar17 + 0x50)) {
              if (*piVar14 < *(int *)(lVar18 + 0x20)) break;
              dVar27 = *(double *)(lVar18 + 0x28);
            }
          }
          if (dVar27 != 0.0) goto LAB_14004bc16;
        }
      }
      if (plVar21 != (longlong *)0x0) {
        LOCK();
        plVar16 = plVar21 + 1;
        lVar18 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar18 == 1) {
          (**(code **)*plVar21)(plVar21);
          LOCK();
          piVar19 = (int *)((longlong)plVar21 + 0xc);
          iVar20 = *piVar19;
          *piVar19 = *piVar19 + -1;
          UNLOCK();
          if (iVar20 == 1) {
            (**(code **)(*plVar21 + 8))(plVar21);
          }
        }
      }
      if (local_f0 != (int *)0x0) {
        piVar19 = local_f0;
        if ((0xfff < (ulonglong)(((longlong)local_e0 - (longlong)local_f0 >> 2) * 4)) &&
           (piVar19 = *(int **)(local_f0 + -2),
           0x1f < (ulonglong)((longlong)local_f0 + (-8 - (longlong)piVar19)))) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34();
        }
        FUN_140004c40(piVar19);
      }
      plVar16 = local_138;
    }
    break;
  case 10:
    if (*(int *)(lVar18 + 0x28) != 1) break;
    if ((*(longlong *)(lVar18 + 0x60) - *(longlong *)(lVar18 + 0x58) & 0xfffffffffffffff0U) == 0)
    break;
    if (*(int *)(lVar18 + 0x44) != 0x7fffffff) {
      if (*(int *)(lVar18 + 0x44) != 0) {
        iVar20 = *(int *)(lVar18 + 0x4c);
        if (iVar20 <= *(int *)(*(longlong *)(*(longlong *)(lVar18 + 0x60) + -0x10) + 0x4c)) {
          do {
            local_100 = CONCAT44(10,iVar20);
            iStack_f8 = 2;
            uStack_f4 = uStack_f4 & 0xffffff00;
            puVar5 = *(undefined8 **)(param_3 + 8);
            if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
              FUN_14003cb70(param_3,puVar5,&local_100);
            }
            else {
              *puVar5 = local_100;
              puVar5[1] = CONCAT44(uStack_f4,2);
              *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
            }
            iVar20 = iVar20 + *(int *)(*plVar16 + 0x44);
          } while (iVar20 <= *(int *)(*(longlong *)(*(longlong *)(*plVar16 + 0x60) + -0x10) + 0x4c))
          ;
        }
      }
      break;
    }
    local_100 = CONCAT44(10,*(undefined4 *)(lVar18 + 0x4c));
    iStack_f8 = 2;
    goto LAB_14004b2f8;
  }
  lVar18 = local_148;
  goto LAB_14004bcfa;
  while( true ) {
    dVar27 = *(double *)(*plVar16 + 0x28);
    plVar16 = plVar16 + 2;
    if (plVar16 == *(longlong **)(local_148 + 0x360)) break;
LAB_14004b552:
    if (*(int *)(lVar24 + 0x4c) < *(int *)(*plVar16 + 0x20)) break;
  }
LAB_14004b569:
  if (dVar9 <= dVar27) {
    if (dVar10 <= dVar27) {
      if (dVar11 <= dVar27) {
        if (dVar12 <= dVar27) {
          local_140[0] = 0x780;
          if (dVar27 < dVar13) {
            local_140[0] = 0x3c0;
          }
        }
        else {
          local_140[0] = 0x1e0;
        }
      }
      else {
        local_140[0] = 0xf0;
      }
    }
    else {
      local_140[0] = 0x78;
    }
  }
  else {
    local_140[0] = 0x3c;
  }
  local_140[0] = *(int *)(*(longlong *)(lVar18 + -0x10) + 0x4c) - local_140[0];
  local_128 = plVar21;
  if (plVar17 != (longlong *)0x0) {
    LOCK();
    plVar16 = plVar17 + 1;
    lVar18 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar18 == 1) {
      (**(code **)*plVar17)(plVar17);
      LOCK();
      piVar19 = (int *)((longlong)plVar17 + 0xc);
      iVar20 = *piVar19;
      *piVar19 = *piVar19 + -1;
      UNLOCK();
      if (iVar20 == 1) {
        (**(code **)(*plVar17 + 8))(plVar17);
      }
    }
  }
  plVar16 = local_138;
LAB_14004b607:
  local_f0 = (int *)0x0;
  piStack_e8 = (int *)0x0;
  local_e0 = (int *)0x0;
  if (plVar16[1] != 0) {
    LOCK();
    piVar19 = (int *)(plVar16[1] + 8);
    *piVar19 = *piVar19 + 1;
    UNLOCK();
  }
  lVar18 = *plVar16;
  plVar17 = (longlong *)plVar16[1];
  local_118 = *(longlong **)(lVar18 + 0x60);
  plVar21 = *(longlong **)(lVar18 + 0x58);
  local_120 = plVar17;
  local_d8 = lVar18;
  plStack_d0 = plVar17;
  if (plVar21 != local_118) {
    do {
      lVar24 = *plVar21;
      plVar16 = local_120;
      if (1 < *(int *)(lVar24 + 0x28) - 3U) {
        iVar20 = *(int *)(lVar18 + 0x4c);
        dVar27 = dVar10;
        for (plVar16 = *(longlong **)(local_148 + 0x358);
            (plVar16 != *(longlong **)(local_148 + 0x360) && (*(int *)(*plVar16 + 0x20) <= iVar20));
            plVar16 = plVar16 + 2) {
          dVar27 = *(double *)(*plVar16 + 0x28);
        }
        if (dVar9 <= dVar27) {
          if (dVar10 <= dVar27) {
            if (dVar11 <= dVar27) {
              if (dVar12 <= dVar27) {
                uVar22 = (dVar27 < dVar13) + 1;
              }
              else {
                uVar22 = 4;
              }
            }
            else {
              uVar22 = 8;
            }
          }
          else {
            uVar22 = 0x10;
          }
        }
        else {
          uVar22 = 0x20;
        }
        if ((local_128 == plVar26) || (*(int *)(lVar24 + 0x4c) <= local_140[0])) {
          iVar4 = *(int *)(lVar24 + 0x4c);
          dVar27 = ceil((double)(iVar4 - iVar20) / (double)(int)(0x780 / (ulonglong)uVar22));
          uVar25 = uStack_f4;
          uVar23 = (ulonglong)((int)dVar27 - 1U);
          if ((int)((int)dVar27 - 1U) < 0) {
            uVar23 = 0;
          }
          local_100 = CONCAT44(*(undefined4 *)(*plVar21 + 0x24),iVar4);
          iStack_f8 = *(int *)(*plVar21 + 0x28);
          uStack_f4 = uStack_f4 & 0xffffff00;
          puVar5 = *(undefined8 **)(param_3 + 8);
          if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
            FUN_14003cb70(param_3,puVar5,&local_100);
          }
          else {
            *puVar5 = local_100;
            puVar5[1] = CONCAT44(uVar25,iStack_f8) & 0xffffff00ffffffff;
            *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
          }
        }
        else {
          uVar25 = (int)((double)(*(int *)(lVar24 + 0x4c) - iVar20) /
                        (double)(int)(0x780 / (ulonglong)uVar22)) - 1;
          uVar23 = (ulonglong)uVar25;
          if ((int)uVar25 < 0) {
            uVar23 = 0;
          }
        }
        if (0 < (int)uVar23) {
          iVar20 = 0x780;
          do {
            local_130[0] = iVar20 / (int)uVar22 + *(int *)(lVar18 + 0x4c);
            if (piStack_e8 == local_e0) {
              FUN_140009c70(&local_f0,piStack_e8,local_130);
            }
            else {
              *piStack_e8 = local_130[0];
              piStack_e8 = piStack_e8 + 1;
            }
            iVar20 = iVar20 + 0x780;
            uVar23 = uVar23 - 1;
          } while (uVar23 != 0);
        }
        plVar1 = local_120;
        if (plVar21[1] != 0) {
          LOCK();
          piVar19 = (int *)(plVar21[1] + 8);
          *piVar19 = *piVar19 + 1;
          UNLOCK();
        }
        lVar18 = *plVar21;
        plVar17 = (longlong *)plVar21[1];
        plVar16 = plVar17;
        local_d8 = lVar18;
        plStack_d0 = plVar17;
        if (local_120 != (longlong *)0x0) {
          LOCK();
          plVar2 = local_120 + 1;
          lVar24 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar24 == 1) {
            puVar5 = (undefined8 *)*local_120;
            local_120 = plVar17;
            (*(code *)*puVar5)(plVar1);
            LOCK();
            piVar19 = (int *)((longlong)plVar1 + 0xc);
            iVar20 = *piVar19;
            *piVar19 = *piVar19 + -1;
            UNLOCK();
            plVar16 = local_120;
            if (iVar20 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
              plVar16 = local_120;
            }
          }
        }
      }
      local_120 = plVar16;
      plVar21 = plVar21 + 2;
    } while (plVar21 != local_118);
    plVar16 = local_138;
  }
  piVar14 = piStack_e8;
  lVar18 = local_148;
  piVar19 = local_f0;
  if ((*(char *)(local_148 + 0x238) == '\0') || (local_128 == plVar26)) {
    for (; piVar19 != piVar14; piVar19 = piVar19 + 1) {
      local_100 = CONCAT44(*(undefined4 *)(*plVar16 + 0x24),*piVar19);
      iStack_f8 = 0;
      uStack_f4._1_3_ = (undefined3)(uStack_f4 >> 8);
      uStack_f4 = CONCAT31(uStack_f4._1_3_,1);
      puVar5 = *(undefined8 **)(param_3 + 8);
      if (puVar5 == *(undefined8 **)(param_3 + 0x10)) {
        FUN_14003cb70(param_3,puVar5,&local_100);
      }
      else {
        *puVar5 = local_100;
        puVar5[1] = (ulonglong)uStack_f4 << 0x20;
        *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
      }
    }
  }
  if (plVar17 != (longlong *)0x0) {
    LOCK();
    plVar26 = plVar17 + 1;
    lVar24 = *plVar26;
    *(int *)plVar26 = (int)*plVar26 + -1;
    UNLOCK();
    if ((int)lVar24 == 1) {
      (**(code **)*plVar17)(plVar17);
      LOCK();
      piVar19 = (int *)((longlong)plVar17 + 0xc);
      iVar20 = *piVar19;
      *piVar19 = *piVar19 + -1;
      UNLOCK();
      if (iVar20 == 1) {
        (**(code **)(*plVar17 + 8))(plVar17);
      }
    }
  }
  if (local_f0 != (int *)0x0) {
    uVar23 = ((longlong)local_e0 - (longlong)local_f0 >> 2) * 4;
    if (0xfff < uVar23) {
      if (0x1f < (ulonglong)((longlong)local_f0 + (-8 - *(longlong *)(local_f0 + -2)))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(*(longlong *)(local_f0 + -2),uVar23 + 0x27);
      }
    }
    FUN_140004c40();
  }
LAB_14004bcfa:
  FUN_14004b1e0(lVar18,*plVar16 + 0x58,param_3);
  local_138 = plVar16 + 2;
  if (local_138 == local_110) goto LAB_14004bdeb;
  goto LAB_14004b2a9;
}


=== FUN_14004beb0 14004beb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14004beb0(longlong param_1,longlong *param_2,longlong param_3)

{
  longlong *plVar1;
  undefined8 uVar2;
  undefined4 *puVar3;
  longlong lVar4;
  longlong lVar5;
  int *piVar6;
  bool bVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  double dVar12;
  int iVar13;
  int *piVar14;
  longlong lVar15;
  longlong *plVar16;
  longlong lVar17;
  longlong *plVar18;
  int *piVar19;
  longlong *plVar20;
  int iVar21;
  longlong *plVar22;
  longlong *plVar23;
  ulonglong uVar24;
  int iVar25;
  int iVar26;
  undefined4 uVar27;
  int iVar28;
  undefined4 uVar29;
  int iVar30;
  undefined4 uVar31;
  undefined1 auStack_168 [32];
  longlong local_148;
  longlong *local_140;
  longlong *local_138;
  longlong local_130;
  longlong *local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *local_110;
  undefined8 local_108;
  int iStack_100;
  uint uStack_fc;
  int local_f8 [2];
  int *local_f0;
  int *piStack_e8;
  int *local_e0;
  longlong local_d8;
  longlong *plStack_d0;
  longlong local_c8;
  int *piStack_c0;
  int *local_b8;
  ulonglong local_b0;
  
  dVar12 = DAT_140398738;
  dVar11 = DAT_140398720;
  dVar10 = DAT_140398710;
  dVar9 = DAT_140398708;
  dVar8 = DAT_1403986f8;
  local_b0 = DAT_1403f19c0 ^ (ulonglong)auStack_168;
  local_c8 = 0;
  piStack_c0 = (int *)0x0;
  local_b8 = (int *)0x0;
  local_138 = (longlong *)*param_2;
  local_118 = (longlong *)param_2[1];
  local_148 = param_1;
  local_130 = param_3;
  local_110 = param_2;
  if (local_138 != local_118) {
    iVar28 = SUB84(DAT_140398708,0);
    uVar29 = (undefined4)((ulonglong)DAT_140398708 >> 0x20);
    iVar30 = (int)DAT_140398678;
    uVar31 = (undefined4)((ulonglong)DAT_140398678 >> 0x20);
    do {
      plVar18 = local_138;
      local_108 = 0;
      iStack_100 = 0;
      uStack_fc = uStack_fc & 0xffffff00;
      lVar17 = *local_138;
      uVar27 = *(undefined4 *)(lVar17 + 0x24);
      switch(uVar27) {
      case 1:
      case 3:
      case 4:
      case 7:
        local_108 = CONCAT44(uVar27,*(undefined4 *)(lVar17 + 0x4c));
        iStack_100 = *(int *)(lVar17 + 0x28);
        goto LAB_14004bfd2;
      case 2:
        bVar7 = false;
        if ((*(char *)(local_148 + 0x23b) != '\0') || (0 < *(int *)(local_148 + 4))) {
          for (plVar20 = *(longlong **)(lVar17 + 0x58); plVar20 != *(longlong **)(lVar17 + 0x60);
              plVar20 = plVar20 + 2) {
            if (*(int *)(*plVar20 + 0x24) == 7) goto LAB_14004c0e6;
          }
          plVar20 = (longlong *)local_110[1];
          plVar22 = (longlong *)*local_110;
          if (plVar22 != plVar20) {
            piVar19 = piStack_c0;
            do {
              lVar17 = *plVar22;
              if ((*(int *)(lVar17 + 0x24) - 5U < 2) && (*(int *)(lVar17 + 0x28) == 1)) {
                lVar4 = *plVar18;
                if ((*(int *)(lVar4 + 0x4c) == *(int *)(lVar17 + 0x4c)) &&
                   ((*(int *)(lVar4 + 0x38) == *(int *)(lVar17 + 0x38) &&
                    (*(int *)(lVar4 + 0x3c) == *(int *)(lVar17 + 0x3c))))) {
                  piVar14 = (int *)thunk_FUN_1400f0ec0(local_c8,piVar19,
                                                       *(undefined4 *)(lVar17 + 0x20));
                  piVar19 = piStack_c0;
                  if (piVar14 == piStack_c0) {
                    bVar7 = true;
                    local_f8[0] = *(int *)(*plVar22 + 0x20);
                    if (piStack_c0 == local_b8) {
                      FUN_140009c70(&local_c8,piStack_c0,local_f8);
                      piVar19 = piStack_c0;
                    }
                    else {
                      *piStack_c0 = local_f8[0];
                      piStack_c0 = piStack_c0 + 1;
                      piVar19 = piStack_c0;
                    }
                  }
                }
              }
              plVar22 = plVar22 + 2;
            } while (plVar22 != plVar20);
            if (bVar7) break;
          }
        }
LAB_14004c0e6:
        lVar17 = *plVar18;
        local_108 = CONCAT44(*(undefined4 *)(lVar17 + 0x24),*(undefined4 *)(lVar17 + 0x4c));
        iStack_100 = *(int *)(lVar17 + 0x28);
LAB_14004bfd2:
        puVar3 = *(undefined4 **)(param_3 + 8);
        if (puVar3 == *(undefined4 **)(param_3 + 0x10)) {
          FUN_14003cb70(param_3,puVar3,&local_108);
          break;
        }
        *puVar3 = (undefined4)local_108;
        puVar3[1] = local_108._4_4_;
        puVar3[2] = iStack_100;
        puVar3[3] = uStack_fc;
        *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
        lVar17 = local_148;
        goto LAB_14004c5fa;
      case 5:
      case 6:
        iVar21 = *(int *)(lVar17 + 0x28);
        if ((iVar21 == 1) &&
           ((*(longlong *)(lVar17 + 0x60) - *(longlong *)(lVar17 + 0x58) & 0xfffffffffffffff0U) != 0
           )) {
          local_108 = CONCAT44(uVar27,*(undefined4 *)(lVar17 + 0x4c));
          puVar3 = *(undefined4 **)(param_3 + 8);
          iStack_100 = iVar21;
          if (puVar3 == *(undefined4 **)(param_3 + 0x10)) {
            FUN_14003cb70(param_3,puVar3,&local_108);
          }
          else {
            *puVar3 = *(undefined4 *)(lVar17 + 0x4c);
            puVar3[1] = uVar27;
            puVar3[2] = 1;
            puVar3[3] = uStack_fc;
            *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
          }
          lVar17 = *(longlong *)(*plVar18 + 0x60);
          lVar4 = *(longlong *)(lVar17 + -0x10);
          iVar21 = *(int *)(lVar4 + 0x4c);
          local_140 = *(longlong **)(lVar4 + 0x60);
          plVar20 = *(longlong **)(lVar4 + 0x58);
joined_r0x00014004c175:
          if (plVar20 != local_140) {
            if (*(int *)(*plVar20 + 0x24) != 7) goto code_r0x00014004c189;
            if (plVar18[1] != 0) {
              LOCK();
              piVar19 = (int *)(plVar18[1] + 8);
              *piVar19 = *piVar19 + 1;
              UNLOCK();
            }
            plVar22 = (longlong *)plVar18[1];
            lVar4 = *(longlong *)(*plVar18 + 0x58);
            iVar21 = (int)(*(longlong *)(*plVar18 + 0x60) - lVar4 >> 4);
            plVar16 = plVar22;
            if (-1 < iVar21 + -2) {
              lVar15 = (longlong)iVar21 + -2;
              lVar5 = *(longlong *)(lVar4 + 8 + lVar15 * 0x10);
              if (lVar5 != 0) {
                LOCK();
                piVar19 = (int *)(lVar5 + 8);
                *piVar19 = *piVar19 + 1;
                UNLOCK();
              }
              plVar16 = *(longlong **)(lVar4 + 8 + lVar15 * 0x10);
              if (plVar22 != (longlong *)0x0) {
                LOCK();
                plVar23 = plVar22 + 1;
                lVar4 = *plVar23;
                *(int *)plVar23 = (int)*plVar23 + -1;
                UNLOCK();
                if ((int)lVar4 == 1) {
                  (**(code **)*plVar22)(plVar22);
                  LOCK();
                  piVar19 = (int *)((longlong)plVar22 + 0xc);
                  iVar21 = *piVar19;
                  *piVar19 = *piVar19 + -1;
                  UNLOCK();
                  if (iVar21 == 1) {
                    (**(code **)(*plVar22 + 8))(plVar22);
                  }
                }
              }
            }
            iVar21 = *(int *)(*(longlong *)(lVar17 + -0x10) + 0x4c);
            iVar26 = iVar28;
            uVar27 = uVar29;
            for (plVar22 = *(longlong **)(local_148 + 0x358);
                (plVar22 != *(longlong **)(local_148 + 0x360) &&
                (*(int *)(*plVar22 + 0x20) <= iVar21 + -0x1e0)); plVar22 = plVar22 + 2) {
              uVar2 = *(undefined8 *)(*plVar22 + 0x28);
              iVar26 = (int)uVar2;
              uVar27 = (undefined4)((ulonglong)uVar2 >> 0x20);
            }
            if (dVar8 < (double)CONCAT44(uVar27,iVar26) || dVar8 == (double)CONCAT44(uVar27,iVar26))
            {
              if (dVar9 < (double)CONCAT44(uVar27,iVar26) ||
                  dVar9 == (double)CONCAT44(uVar27,iVar26)) {
                if (dVar10 < (double)CONCAT44(uVar27,iVar26) ||
                    dVar10 == (double)CONCAT44(uVar27,iVar26)) {
                  if (dVar11 < (double)CONCAT44(uVar27,iVar26) ||
                      dVar11 == (double)CONCAT44(uVar27,iVar26)) {
                    iVar25 = 0x780;
                    if ((double)CONCAT44(uVar27,iVar26) <= dVar12 &&
                        dVar12 != (double)CONCAT44(uVar27,iVar26)) {
                      iVar25 = 0x3c0;
                    }
                  }
                  else {
                    iVar25 = 0x1e0;
                  }
                }
                else {
                  iVar25 = 0xf0;
                }
              }
              else {
                iVar25 = 0x78;
              }
            }
            else {
              iVar25 = 0x3c;
            }
            iVar21 = iVar21 - iVar25;
            if (plVar16 != (longlong *)0x0) {
              LOCK();
              plVar22 = plVar16 + 1;
              lVar17 = *plVar22;
              *(int *)plVar22 = (int)*plVar22 + -1;
              UNLOCK();
              if ((int)lVar17 == 1) {
                (**(code **)*plVar16)(plVar16);
                LOCK();
                piVar19 = (int *)((longlong)plVar16 + 0xc);
                iVar26 = *piVar19;
                *piVar19 = *piVar19 + -1;
                UNLOCK();
                if (iVar26 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
          }
          local_f0 = (int *)0x0;
          piStack_e8 = (int *)0x0;
          local_e0 = (int *)0x0;
          if (plVar18[1] != 0) {
            LOCK();
            piVar19 = (int *)(plVar18[1] + 8);
            *piVar19 = *piVar19 + 1;
            UNLOCK();
          }
          lVar17 = *plVar18;
          plVar16 = (longlong *)plVar18[1];
          plVar18 = *(longlong **)(lVar17 + 0x60);
          plVar22 = *(longlong **)(lVar17 + 0x58);
          local_128 = plVar16;
          local_120 = plVar18;
          local_d8 = lVar17;
          plStack_d0 = plVar16;
          if (plVar22 != plVar18) {
            do {
              lVar4 = *plVar22;
              iVar26 = *(int *)(lVar4 + 0x28);
              if (1 < iVar26 - 3U) {
                if ((plVar20 == local_140) || (*(int *)(lVar4 + 0x4c) <= iVar21)) {
                  uVar27 = *(undefined4 *)(lVar4 + 0x24);
                  local_108 = CONCAT44(uVar27,*(undefined4 *)(lVar4 + 0x4c));
                  uStack_fc = uStack_fc & 0xffffff00;
                  puVar3 = *(undefined4 **)(local_130 + 8);
                  iStack_100 = iVar26;
                  if (puVar3 == *(undefined4 **)(local_130 + 0x10)) {
                    FUN_14003cb70(local_130,puVar3,&local_108);
                  }
                  else {
                    *puVar3 = *(undefined4 *)(lVar4 + 0x4c);
                    puVar3[1] = uVar27;
                    puVar3[2] = iVar26;
                    puVar3[3] = uStack_fc;
                    *(longlong *)(local_130 + 8) = *(longlong *)(local_130 + 8) + 0x10;
                  }
                }
                lVar4 = local_148;
                iVar26 = *(int *)(lVar17 + 0x4c);
                plVar23 = plVar16;
                if (iVar26 < *(int *)(*plVar22 + 0x4c)) {
                  do {
                    iVar25 = iVar28;
                    uVar27 = uVar29;
                    for (plVar18 = *(longlong **)(lVar4 + 0x358);
                        (plVar18 != *(longlong **)(lVar4 + 0x360) &&
                        (*(int *)(*plVar18 + 0x20) <= iVar26)); plVar18 = plVar18 + 2) {
                      uVar2 = *(undefined8 *)(*plVar18 + 0x28);
                      iVar25 = (int)uVar2;
                      uVar27 = (undefined4)((ulonglong)uVar2 >> 0x20);
                    }
                    if (dVar8 < (double)CONCAT44(uVar27,iVar25) ||
                        dVar8 == (double)CONCAT44(uVar27,iVar25)) {
                      if (dVar9 < (double)CONCAT44(uVar27,iVar25) ||
                          dVar9 == (double)CONCAT44(uVar27,iVar25)) {
                        if (dVar10 < (double)CONCAT44(uVar27,iVar25) ||
                            dVar10 == (double)CONCAT44(uVar27,iVar25)) {
                          if (dVar11 < (double)CONCAT44(uVar27,iVar25) ||
                              dVar11 == (double)CONCAT44(uVar27,iVar25)) {
                            iVar13 = 0x780;
                            if ((double)CONCAT44(uVar27,iVar25) <= dVar12 &&
                                dVar12 != (double)CONCAT44(uVar27,iVar25)) {
                              iVar13 = 0x3c0;
                            }
                          }
                          else {
                            iVar13 = 0x1e0;
                          }
                        }
                        else {
                          iVar13 = 0xf0;
                        }
                      }
                      else {
                        iVar13 = 0x78;
                      }
                    }
                    else {
                      iVar13 = 0x3c;
                    }
                    local_f8[0] = iVar26 + iVar13;
                    if ((local_f8[0] < *(int *)(*plVar22 + 0x4c)) && (local_f8[0] <= iVar21)) {
                      if (piStack_e8 == local_e0) {
                        FUN_140009c70(&local_f0,piStack_e8,local_f8);
                      }
                      else {
                        *piStack_e8 = local_f8[0];
                        piStack_e8 = piStack_e8 + 1;
                      }
                    }
                    iVar26 = local_f8[0];
                  } while (local_f8[0] < *(int *)(*plVar22 + 0x4c));
                  plVar23 = local_128;
                  plVar18 = local_120;
                }
                if (plVar22[1] != 0) {
                  LOCK();
                  piVar19 = (int *)(plVar22[1] + 8);
                  *piVar19 = *piVar19 + 1;
                  UNLOCK();
                }
                lVar17 = *plVar22;
                plVar16 = (longlong *)plVar22[1];
                local_128 = plVar16;
                local_d8 = lVar17;
                plStack_d0 = plVar16;
                if (plVar23 != (longlong *)0x0) {
                  LOCK();
                  plVar1 = plVar23 + 1;
                  lVar4 = *plVar1;
                  *(int *)plVar1 = (int)*plVar1 + -1;
                  UNLOCK();
                  if ((int)lVar4 == 1) {
                    (**(code **)*plVar23)(plVar23);
                    LOCK();
                    piVar19 = (int *)((longlong)plVar23 + 0xc);
                    iVar26 = *piVar19;
                    *piVar19 = *piVar19 + -1;
                    UNLOCK();
                    if (iVar26 == 1) {
                      (**(code **)(*plVar23 + 8))(plVar23);
                    }
                  }
                }
              }
              plVar22 = plVar22 + 2;
            } while (plVar22 != plVar18);
          }
          piVar14 = piStack_e8;
          param_3 = local_130;
          plVar18 = local_138;
          lVar17 = local_148;
          piVar19 = local_f0;
          if ((*(char *)(local_148 + 0x238) == '\0') || (plVar20 == local_140)) {
            for (; piVar19 != piVar14; piVar19 = piVar19 + 1) {
              iVar21 = *(int *)(*plVar18 + 0x24);
              local_108 = CONCAT44(iVar21,*piVar19);
              iStack_100 = 0;
              uStack_fc._1_3_ = (undefined3)(uStack_fc >> 8);
              uStack_fc = CONCAT31(uStack_fc._1_3_,1);
              piVar6 = *(int **)(param_3 + 8);
              if (piVar6 == *(int **)(param_3 + 0x10)) {
                FUN_14003cb70(param_3,piVar6,&local_108);
              }
              else {
                *piVar6 = *piVar19;
                piVar6[1] = iVar21;
                piVar6[2] = 0;
                piVar6[3] = uStack_fc;
                *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
              }
            }
          }
          if (plVar16 != (longlong *)0x0) {
            LOCK();
            plVar18 = plVar16 + 1;
            lVar4 = *plVar18;
            *(int *)plVar18 = (int)*plVar18 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar16)(plVar16);
              LOCK();
              piVar19 = (int *)((longlong)plVar16 + 0xc);
              iVar21 = *piVar19;
              *piVar19 = *piVar19 + -1;
              UNLOCK();
              if (iVar21 == 1) {
                (**(code **)(*plVar16 + 8))(plVar16);
              }
            }
          }
          if (local_f0 != (int *)0x0) {
            uVar24 = ((longlong)local_e0 - (longlong)local_f0 >> 2) * 4;
            if (0xfff < uVar24) {
              if (0x1f < (ulonglong)((longlong)local_f0 + (-8 - *(longlong *)(local_f0 + -2)))) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(*(longlong *)(local_f0 + -2),uVar24 + 0x27);
              }
            }
            FUN_140004c40();
          }
          goto LAB_14004c5f5;
        }
        break;
      case 8:
      case 9:
        if ((*(int *)(lVar17 + 0x28) != 1) ||
           (lVar4 = *(longlong *)(lVar17 + 0x60),
           (lVar4 - *(longlong *)(lVar17 + 0x58) & 0xfffffffffffffff0U) == 0)) break;
        iVar21 = *(int *)(*(longlong *)(lVar4 + -0x10) + 0x4c);
        if (*(int *)(*(longlong *)(lVar4 + -0x10) + 0x28) == 6) {
          if (local_138[1] != 0) {
            LOCK();
            piVar19 = (int *)(local_138[1] + 8);
            *piVar19 = *piVar19 + 1;
            UNLOCK();
          }
          plVar20 = (longlong *)local_138[1];
          lVar17 = *(longlong *)(*local_138 + 0x58);
          iVar21 = (int)(*(longlong *)(*local_138 + 0x60) - lVar17 >> 4);
          plVar22 = plVar20;
          if (-1 < iVar21 + -2) {
            lVar15 = (longlong)iVar21 + -2;
            lVar5 = *(longlong *)(lVar17 + 8 + lVar15 * 0x10);
            if (lVar5 != 0) {
              LOCK();
              piVar19 = (int *)(lVar5 + 8);
              *piVar19 = *piVar19 + 1;
              UNLOCK();
            }
            plVar22 = *(longlong **)(lVar17 + 8 + lVar15 * 0x10);
            if (plVar20 != (longlong *)0x0) {
              LOCK();
              plVar16 = plVar20 + 1;
              lVar17 = *plVar16;
              *(int *)plVar16 = (int)*plVar16 + -1;
              UNLOCK();
              if ((int)lVar17 == 1) {
                (**(code **)*plVar20)(plVar20);
                LOCK();
                piVar19 = (int *)((longlong)plVar20 + 0xc);
                iVar21 = *piVar19;
                *piVar19 = *piVar19 + -1;
                UNLOCK();
                if (iVar21 == 1) {
                  (**(code **)(*plVar20 + 8))(plVar20);
                }
              }
            }
          }
          plVar20 = *(longlong **)(local_148 + 0x358);
          iVar26 = iVar28;
          uVar27 = uVar29;
          if (plVar20 != *(longlong **)(local_148 + 0x360)) {
            do {
              if (*(int *)(*(longlong *)(lVar4 + -0x10) + 0x4c) + -0x1e0 < *(int *)(*plVar20 + 0x20)
                 ) break;
              uVar2 = *(undefined8 *)(*plVar20 + 0x28);
              iVar26 = (int)uVar2;
              uVar27 = (undefined4)((ulonglong)uVar2 >> 0x20);
              plVar20 = plVar20 + 2;
            } while (plVar20 != *(longlong **)(local_148 + 0x360));
          }
          if (dVar8 < (double)CONCAT44(uVar27,iVar26) || dVar8 == (double)CONCAT44(uVar27,iVar26)) {
            if (dVar9 < (double)CONCAT44(uVar27,iVar26) || dVar9 == (double)CONCAT44(uVar27,iVar26))
            {
              if (dVar10 < (double)CONCAT44(uVar27,iVar26) ||
                  dVar10 == (double)CONCAT44(uVar27,iVar26)) {
                if (dVar11 < (double)CONCAT44(uVar27,iVar26) ||
                    dVar11 == (double)CONCAT44(uVar27,iVar26)) {
                  iVar21 = 0x780;
                  if ((double)CONCAT44(uVar27,iVar26) <= dVar12 &&
                      dVar12 != (double)CONCAT44(uVar27,iVar26)) {
                    iVar21 = 0x3c0;
                  }
                }
                else {
                  iVar21 = 0x1e0;
                }
              }
              else {
                iVar21 = 0xf0;
              }
            }
            else {
              iVar21 = 0x78;
            }
          }
          else {
            iVar21 = 0x3c;
          }
          iVar21 = *(int *)(*(longlong *)(lVar4 + -0x10) + 0x4c) - iVar21;
          if (plVar22 != (longlong *)0x0) {
            LOCK();
            plVar20 = plVar22 + 1;
            lVar17 = *plVar20;
            *(int *)plVar20 = (int)*plVar20 + -1;
            UNLOCK();
            if ((int)lVar17 == 1) {
              (**(code **)*plVar22)(plVar22);
              LOCK();
              piVar19 = (int *)((longlong)plVar22 + 0xc);
              iVar26 = *piVar19;
              *piVar19 = *piVar19 + -1;
              UNLOCK();
              if (iVar26 == 1) {
                (**(code **)(*plVar22 + 8))(plVar22);
              }
            }
          }
        }
        iVar26 = 0;
        local_f0 = (int *)0x0;
        piStack_e8 = (int *)0x0;
        local_e0 = (int *)0x0;
        if (plVar18[1] != 0) {
          LOCK();
          piVar19 = (int *)(plVar18[1] + 8);
          *piVar19 = *piVar19 + 1;
          UNLOCK();
        }
        lVar17 = *plVar18;
        plVar22 = (longlong *)plVar18[1];
        plVar18 = *(longlong **)(lVar17 + 0x60);
        plVar20 = *(longlong **)(lVar17 + 0x58);
        local_d8 = lVar17;
        local_140 = plVar22;
        plStack_d0 = plVar22;
        piVar19 = local_f0;
        piVar14 = piStack_e8;
        lVar4 = local_148;
        plVar16 = local_138;
        iVar25 = local_f8[0];
        while( true ) {
          local_148 = lVar4;
          local_138 = plVar16;
          local_f8[0] = iVar25;
          local_f0 = piVar19;
          piStack_e8 = piVar14;
          if (plVar20 == plVar18) break;
          if (1 < *(int *)(*plVar20 + 0x28) - 3U) {
            plVar16 = *(longlong **)(lVar4 + 0x358);
            iVar26 = iVar28;
            uVar27 = uVar29;
            if (plVar16 != *(longlong **)(lVar4 + 0x360)) {
              do {
                if (*(int *)(lVar17 + 0x4c) < *(int *)(*plVar16 + 0x20)) break;
                uVar2 = *(undefined8 *)(*plVar16 + 0x28);
                iVar26 = (int)uVar2;
                uVar27 = (undefined4)((ulonglong)uVar2 >> 0x20);
                plVar16 = plVar16 + 2;
              } while (plVar16 != *(longlong **)(lVar4 + 0x360));
            }
            if (dVar8 < (double)CONCAT44(uVar27,iVar26) || dVar8 == (double)CONCAT44(uVar27,iVar26))
            {
              if (dVar9 < (double)CONCAT44(uVar27,iVar26) ||
                  dVar9 == (double)CONCAT44(uVar27,iVar26)) {
                if (dVar10 < (double)CONCAT44(uVar27,iVar26) ||
                    dVar10 == (double)CONCAT44(uVar27,iVar26)) {
                  if (dVar11 < (double)CONCAT44(uVar27,iVar26) ||
                      dVar11 == (double)CONCAT44(uVar27,iVar26)) {
                    iVar13 = 0x780;
                    if ((double)CONCAT44(uVar27,iVar26) <= dVar12 &&
                        dVar12 != (double)CONCAT44(uVar27,iVar26)) {
                      iVar13 = 0x3c0;
                    }
                  }
                  else {
                    iVar13 = 0x1e0;
                  }
                }
                else {
                  iVar13 = 0xf0;
                }
              }
              else {
                iVar13 = 0x78;
              }
            }
            else {
              iVar13 = 0x3c;
            }
            local_f8[0] = *(int *)(lVar17 + 0x4c) + iVar13;
            lVar17 = *plVar20;
            plVar16 = plVar22;
            if (local_f8[0] < *(int *)(lVar17 + 0x4c)) {
              do {
                iVar26 = iVar28;
                uVar27 = uVar29;
                for (plVar22 = *(longlong **)(lVar4 + 0x358);
                    (plVar22 != *(longlong **)(lVar4 + 0x360) &&
                    (*(int *)(*plVar22 + 0x20) <= local_f8[0])); plVar22 = plVar22 + 2) {
                  uVar2 = *(undefined8 *)(*plVar22 + 0x28);
                  iVar26 = (int)uVar2;
                  uVar27 = (undefined4)((ulonglong)uVar2 >> 0x20);
                }
                if (dVar8 < (double)CONCAT44(uVar27,iVar26) ||
                    dVar8 == (double)CONCAT44(uVar27,iVar26)) {
                  if (dVar9 < (double)CONCAT44(uVar27,iVar26) ||
                      dVar9 == (double)CONCAT44(uVar27,iVar26)) {
                    if (dVar10 < (double)CONCAT44(uVar27,iVar26) ||
                        dVar10 == (double)CONCAT44(uVar27,iVar26)) {
                      if (dVar11 < (double)CONCAT44(uVar27,iVar26) ||
                          dVar11 == (double)CONCAT44(uVar27,iVar26)) {
                        iVar25 = 0x780;
                        if ((double)CONCAT44(uVar27,iVar26) <= dVar12 &&
                            dVar12 != (double)CONCAT44(uVar27,iVar26)) {
                          iVar25 = 0x3c0;
                        }
                      }
                      else {
                        iVar25 = 0x1e0;
                      }
                    }
                    else {
                      iVar25 = 0xf0;
                    }
                  }
                  else {
                    iVar25 = 0x78;
                  }
                }
                else {
                  iVar25 = 0x3c;
                }
                local_f8[0] = local_f8[0] + iVar25;
                if ((local_f8[0] < *(int *)(*plVar20 + 0x4c)) && (local_f8[0] <= iVar21)) {
                  if (piStack_e8 == local_e0) {
                    iVar26 = FUN_140009c70(&local_f0,piStack_e8,local_f8);
                  }
                  else {
                    *piStack_e8 = local_f8[0];
                    piStack_e8 = piStack_e8 + 1;
                  }
                }
                lVar17 = *plVar20;
              } while (local_f8[0] < *(int *)(lVar17 + 0x4c));
              plVar16 = local_140;
              param_3 = local_130;
              iVar25 = local_f8[0];
            }
            local_f8[0] = iVar25;
            iVar25 = *(int *)(lVar17 + 0x28);
            if ((iVar25 == 2) || (iVar25 == 5)) {
              iVar26 = *(int *)(lVar17 + 0x4c);
              iVar13 = *(int *)(lVar17 + 0x24);
              local_108 = CONCAT44(iVar13,iVar26);
              uStack_fc = uStack_fc & 0xffffff00;
              piVar19 = *(int **)(param_3 + 8);
              iStack_100 = iVar25;
              if (piVar19 == *(int **)(param_3 + 0x10)) {
                iVar26 = FUN_14003cb70(param_3,piVar19,&local_108);
              }
              else {
                *piVar19 = iVar26;
                piVar19[1] = iVar13;
                piVar19[2] = iVar25;
                piVar19[3] = uStack_fc;
                *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
              }
            }
            if (plVar20[1] != 0) {
              LOCK();
              piVar19 = (int *)(plVar20[1] + 8);
              *piVar19 = *piVar19 + 1;
              UNLOCK();
            }
            lVar17 = *plVar20;
            plVar22 = (longlong *)plVar20[1];
            local_140 = plVar22;
            local_d8 = lVar17;
            plStack_d0 = plVar22;
            if (plVar16 != (longlong *)0x0) {
              LOCK();
              plVar23 = plVar16 + 1;
              lVar4 = *plVar23;
              *(int *)plVar23 = (int)*plVar23 + -1;
              UNLOCK();
              if ((int)lVar4 == 1) {
                iVar26 = (**(code **)*plVar16)(plVar16);
                LOCK();
                piVar19 = (int *)((longlong)plVar16 + 0xc);
                iVar25 = *piVar19;
                *piVar19 = *piVar19 + -1;
                UNLOCK();
                if (iVar25 == 1) {
                  iVar26 = (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
          }
          plVar20 = plVar20 + 2;
          piVar19 = local_f0;
          piVar14 = piStack_e8;
          lVar4 = local_148;
          plVar16 = local_138;
          iVar25 = local_f8[0];
        }
        if (piVar19 != piVar14) {
          do {
            iVar21 = *piVar19;
            if (*(char *)(lVar4 + 0x238) == '\0') {
LAB_14004caa6:
              iVar26 = *(int *)(*plVar16 + 0x24);
              local_108 = CONCAT44(iVar26,iVar21);
              iStack_100 = 0;
              uStack_fc = CONCAT31(uStack_fc._1_3_,1);
              piVar6 = *(int **)(param_3 + 8);
              if (piVar6 == *(int **)(param_3 + 0x10)) {
                iVar26 = FUN_14003cb70(param_3,piVar6,&local_108);
              }
              else {
                *piVar6 = iVar21;
                piVar6[1] = iVar26;
                piVar6[2] = 0;
                piVar6[3] = uStack_fc;
                *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
                iVar26 = iVar21;
              }
            }
            else {
              plVar18 = *(longlong **)(lVar4 + 0x340);
              iVar26 = iVar30;
              uVar27 = uVar31;
              if (plVar18 != *(longlong **)(lVar4 + 0x348)) {
                do {
                  lVar17 = *plVar18;
                  if (*(int *)(lVar17 + 0x24) == *(int *)(*plVar16 + 0x50)) {
                    if (iVar21 < *(int *)(lVar17 + 0x20)) break;
                    iVar26 = (int)*(undefined8 *)(lVar17 + 0x28);
                    uVar27 = (undefined4)((ulonglong)*(undefined8 *)(lVar17 + 0x28) >> 0x20);
                  }
                  plVar18 = plVar18 + 2;
                } while (plVar18 != *(longlong **)(lVar4 + 0x348));
              }
              if ((double)CONCAT44(uVar27,iVar26) != 0.0) goto LAB_14004caa6;
            }
            piVar19 = piVar19 + 1;
          } while (piVar19 != piVar14);
          plVar22 = local_140;
        }
        if (plVar22 != (longlong *)0x0) {
          LOCK();
          plVar18 = plVar22 + 1;
          lVar17 = *plVar18;
          *(int *)plVar18 = (int)*plVar18 + -1;
          UNLOCK();
          if ((int)lVar17 == 1) {
            iVar26 = (**(code **)*plVar22)(plVar22);
            LOCK();
            piVar19 = (int *)((longlong)plVar22 + 0xc);
            iVar21 = *piVar19;
            *piVar19 = *piVar19 + -1;
            UNLOCK();
            if (iVar21 == 1) {
              iVar26 = (**(code **)(*plVar22 + 8))(plVar22);
            }
          }
        }
        if (local_f0 != (int *)0x0) {
          uVar24 = ((longlong)local_e0 - (longlong)local_f0 >> 2) * 4;
          piVar19 = local_f0;
          if (0xfff < uVar24) {
            piVar19 = *(int **)(local_f0 + -2);
            if (0x1f < (ulonglong)((longlong)local_f0 + (-8 - (longlong)piVar19))) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34(iVar26,uVar24 + 0x27);
            }
          }
          FUN_140004c40(piVar19);
        }
        lVar17 = local_148;
LAB_14004c5f5:
        plVar18 = local_138;
        goto LAB_14004c5fa;
      case 10:
        if ((*(int *)(lVar17 + 0x28) == 1) &&
           ((*(longlong *)(lVar17 + 0x60) - *(longlong *)(lVar17 + 0x58) & 0xfffffffffffffff0U) != 0
           )) {
          if (*(int *)(lVar17 + 0x44) == 0x7fffffff) {
            local_108 = CONCAT44(10,*(undefined4 *)(lVar17 + 0x4c));
            iStack_100 = 2;
            goto LAB_14004bfd2;
          }
          if ((*(int *)(lVar17 + 0x44) != 0) &&
             (iVar21 = *(int *)(lVar17 + 0x4c),
             iVar21 <= *(int *)(*(longlong *)(*(longlong *)(lVar17 + 0x60) + -0x10) + 0x4c))) {
            do {
              local_108 = CONCAT44(10,iVar21);
              iStack_100 = 2;
              uStack_fc = uStack_fc & 0xffffff00;
              piVar19 = *(int **)(param_3 + 8);
              if (piVar19 == *(int **)(param_3 + 0x10)) {
                FUN_14003cb70(param_3,piVar19,&local_108);
              }
              else {
                *piVar19 = iVar21;
                piVar19[1] = 10;
                piVar19[2] = 2;
                piVar19[3] = uStack_fc;
                *(longlong *)(param_3 + 8) = *(longlong *)(param_3 + 8) + 0x10;
              }
              iVar21 = iVar21 + *(int *)(*plVar18 + 0x44);
            } while (iVar21 <= *(int *)(*(longlong *)(*(longlong *)(*plVar18 + 0x60) + -0x10) + 0x4c
                                       ));
            lVar17 = local_148;
            goto LAB_14004c5fa;
          }
        }
      }
      lVar17 = local_148;
LAB_14004c5fa:
      FUN_14004beb0(lVar17,*plVar18 + 0x58,param_3);
      local_138 = plVar18 + 2;
    } while (local_138 != local_118);
  }
  if (local_c8 != 0) {
    uVar24 = (longlong)local_b8 - local_c8 & 0xfffffffffffffffc;
    lVar17 = local_c8;
    if (0xfff < uVar24) {
      uVar24 = uVar24 + 0x27;
      lVar17 = *(longlong *)(local_c8 + -8);
      if (0x1f < (local_c8 - lVar17) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34();
      }
    }
    FUN_140004c40(lVar17,uVar24);
  }
  return;
code_r0x00014004c189:
  plVar20 = plVar20 + 2;
  goto joined_r0x00014004c175;
}


=== FUN_1402a8e70 1402a8e70

ulonglong FUN_1402a8e70(void)

{
  BOOL BVar1;
  longlong lVar2;
  ulonglong uVar3;
  LARGE_INTEGER local_res8 [4];
  
  if ((((DAT_1404056d0 == -1) || (BVar1 = QueryPerformanceCounter(local_res8), BVar1 == 0)) ||
      (lVar2 = local_res8[0].QuadPart - DAT_1404056d0, lVar2 < 0)) ||
     (uVar3 = ((lVar2 % DAT_1404056c8) * 1000) / DAT_1404056c8 + (lVar2 / DAT_1404056c8) * 1000,
     0x7fffffff < (longlong)uVar3)) {
    return 0xffffffff;
  }
  return uVar3 & 0xffffffff;
}


